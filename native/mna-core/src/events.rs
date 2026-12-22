use std::convert::Infallible;
use std::time::Duration;

use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::Value;
use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};
use tokio::sync::{broadcast, mpsc};
use tokio_stream::wrappers::ReceiverStream;

use crate::error::ApiResult;

#[derive(Debug, Clone, FromRow)]
pub struct EventRow {
    pub seq: i64,
    pub id: String,
    pub session_id: Option<String>,
    pub job_id: Option<String>,
    pub event_type: String,
    pub payload_json: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DomainEvent {
    pub seq: i64,
    pub id: String,
    pub session_id: Option<String>,
    pub job_id: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub payload: Value,
    pub created_at: i64,
}

impl From<EventRow> for DomainEvent {
    fn from(row: EventRow) -> Self {
        let payload = serde_json::from_str(&row.payload_json).unwrap_or(Value::Null);
        Self {
            seq: row.seq,
            id: row.id,
            session_id: row.session_id,
            job_id: row.job_id,
            kind: row.event_type,
            payload,
            created_at: row.created_at,
        }
    }
}

#[derive(Clone)]
pub struct EventBus {
    tx: broadcast::Sender<DomainEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(2048);
        Self { tx }
    }

    pub fn publish(&self, event: &DomainEvent) {
        // No subscribers is a normal condition (e.g., headless API use).
        let _ = self.tx.send(event.clone());
    }

    pub fn subscribe(&self) -> broadcast::Receiver<DomainEvent> {
        self.tx.subscribe()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

/// Inserts an event using any SQLite executor (pool or transaction) and returns the persisted row.
pub async fn insert_event<'e, E>(
    executor: E,
    session_id: Option<&str>,
    job_id: Option<&str>,
    kind: &str,
    payload: &Value,
) -> Result<DomainEvent, sqlx::Error>
where
    E: sqlx::Executor<'e, Database = Sqlite>,
{
    let payload_text = payload.to_string();
    let row: EventRow = sqlx::query_as(
        "INSERT INTO events (id, session_id, job_id, event_type, payload_json, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
         RETURNING seq, id, session_id, job_id, event_type, payload_json, created_at",
    )
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(session_id)
    .bind(job_id)
    .bind(kind)
    .bind(payload_text)
    .bind(now())
    .fetch_one(executor)
    .await?;
    Ok(row.into())
}

#[derive(Debug, Clone, Default)]
pub struct EventFilter {
    pub session_id: Option<String>,
    pub job_id: Option<String>,
}

impl EventFilter {
    pub fn matches(&self, event: &DomainEvent) -> bool {
        if let Some(session) = &self.session_id
            && event.session_id.as_deref() != Some(session.as_str())
        {
            return false;
        }
        if let Some(job) = &self.job_id
            && event.job_id.as_deref() != Some(job.as_str())
        {
            return false;
        }
        true
    }
}

pub async fn query_events(
    pool: &SqlitePool,
    filter: &EventFilter,
    after_seq: i64,
    limit: i64,
) -> Result<Vec<DomainEvent>, sqlx::Error> {
    let mut builder: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT seq, id, session_id, job_id, event_type, payload_json, created_at FROM events WHERE seq > ",
    );
    builder.push_bind(after_seq);
    if let Some(session) = &filter.session_id {
        builder.push(" AND session_id = ").push_bind(session);
    }
    if let Some(job) = &filter.job_id {
        builder.push(" AND job_id = ").push_bind(job);
    }
    builder
        .push(" ORDER BY seq ASC LIMIT ")
        .push_bind(limit.clamp(1, 2000));
    let rows: Vec<EventRow> = builder.build_query_as().fetch_all(pool).await?;
    Ok(rows.into_iter().map(DomainEvent::from).collect())
}

/// Streams persisted events first (replay) and then live events, deduplicated by sequence.
pub fn sse_stream(
    pool: SqlitePool,
    bus: EventBus,
    filter: EventFilter,
    after_seq: i64,
) -> Sse<impl futures_util::Stream<Item = Result<SseEvent, Infallible>>> {
    let (tx, rx) = mpsc::channel::<DomainEvent>(256);
    tokio::spawn(async move {
        let mut last_sent = after_seq;
        let mut live = bus.subscribe();
        // Replay history before draining buffered live events. Subscription happens first so no gap exists.
        if let Ok(history) = query_events(&pool, &filter, last_sent, 2000).await {
            for event in history {
                last_sent = last_sent.max(event.seq);
                if tx.send(event).await.is_err() {
                    return;
                }
            }
        }
        loop {
            match live.recv().await {
                Ok(event) => {
                    if event.seq <= last_sent || !filter.matches(&event) {
                        continue;
                    }
                    last_sent = event.seq;
                    if tx.send(event).await.is_err() {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    if let Ok(missing) = query_events(&pool, &filter, last_sent, 2000).await {
                        for event in missing {
                            last_sent = last_sent.max(event.seq);
                            if tx.send(event).await.is_err() {
                                return;
                            }
                        }
                    }
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    let stream = ReceiverStream::new(rx).map(|event| {
        let sse = SseEvent::default()
            .id(event.seq.to_string())
            .event(event.kind.clone())
            .json_data(&event)
            .unwrap_or_else(|_| SseEvent::default().event("serialization_error"));
        Ok::<SseEvent, Infallible>(sse)
    });
    Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn sha256_hex(text: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(text.as_bytes());
    hex::encode(digest)
}

pub fn parse_after_seq(last_event_id: Option<&str>, after_seq: Option<i64>) -> i64 {
    if let Some(raw) = last_event_id
        && let Ok(value) = raw.trim().parse::<i64>()
    {
        return value;
    }
    after_seq.unwrap_or(0).max(0)
}

pub type EventResult = ApiResult<DomainEvent>;
