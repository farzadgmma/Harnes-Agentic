use std::convert::Infallible;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event as SseEvent, Sse};
use futures_util::Stream;
use serde::Deserialize;
use serde_json::json;
use sqlx::FromRow;

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::{
    DomainEvent, EventFilter, insert_event, new_id, now, parse_after_seq, query_events, sse_stream,
};

#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct SessionRow {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub version: i64,
}

const SESSION_COLUMNS: &str = "id, title, status, created_at, updated_at, version";

pub async fn load_session(pool: &sqlx::SqlitePool, id: &str) -> ApiResult<SessionRow> {
    let sql = format!("SELECT {SESSION_COLUMNS} FROM sessions WHERE id = ?1");
    let row: Option<SessionRow> = sqlx::query_as(&sql).bind(id).fetch_optional(pool).await?;
    row.ok_or_else(|| ApiError::not_found("session_not_found", "Session does not exist."))
}

#[derive(Debug, Deserialize)]
pub struct ListSessionsQuery {
    pub limit: Option<i64>,
}

pub async fn list_sessions(
    State(state): State<AppState>,
    Query(query): Query<ListSessionsQuery>,
) -> ApiResult<Json<Vec<SessionRow>>> {
    let limit = query.limit.unwrap_or(200).clamp(1, 500);
    let sql = format!(
        "SELECT {SESSION_COLUMNS} FROM sessions ORDER BY updated_at DESC, created_at DESC LIMIT ?1"
    );
    let rows: Vec<SessionRow> = sqlx::query_as(&sql)
        .bind(limit)
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub title: Option<String>,
}

pub async fn create_session(
    State(state): State<AppState>,
    Json(request): Json<CreateSessionRequest>,
) -> ApiResult<(StatusCode, Json<SessionRow>)> {
    let title = request
        .title
        .unwrap_or_else(|| "New session".to_string())
        .trim()
        .to_string();
    let title_len = title.chars().count();
    if !(1..=240).contains(&title_len) {
        return Err(ApiError::validation(
            "title must be 1..240 characters",
            "title",
        ));
    }
    let id = new_id();
    let timestamp = now();
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO sessions (id, title, status, created_at, updated_at, version) VALUES (?1, ?2, 'active', ?3, ?3, 1)",
    )
    .bind(&id)
    .bind(&title)
    .bind(timestamp)
    .execute(&mut *tx)
    .await?;
    let event = insert_event(
        &mut *tx,
        Some(&id),
        None,
        "session.created",
        &json!({"title": title}),
    )
    .await?;
    tx.commit().await?;
    state.bus.publish(&event);
    Ok((
        StatusCode::CREATED,
        Json(SessionRow {
            id,
            title,
            status: "active".to_string(),
            created_at: timestamp,
            updated_at: timestamp,
            version: 1,
        }),
    ))
}

pub async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    let session = load_session(&state.pool, &id).await?;
    let filter = EventFilter {
        session_id: Some(id),
        job_id: None,
    };
    let events = query_events(&state.pool, &filter, 0, 1000).await?;
    Ok(Json(json!({"session": session, "events": events})))
}

#[derive(Debug, Deserialize)]
pub struct UpdateSessionRequest {
    pub title: Option<String>,
    pub status: Option<String>,
}

pub async fn update_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateSessionRequest>,
) -> ApiResult<Json<SessionRow>> {
    let existing = load_session(&state.pool, &id).await?;
    let title = match request.title {
        Some(value) => {
            let trimmed = value.trim().to_string();
            let len = trimmed.chars().count();
            if !(1..=240).contains(&len) {
                return Err(ApiError::validation(
                    "title must be 1..240 characters",
                    "title",
                ));
            }
            trimmed
        }
        None => existing.title,
    };
    let status = match request.status {
        Some(value) => {
            if !matches!(value.as_str(), "active" | "archived" | "failed") {
                return Err(ApiError::validation(
                    "status must be active, archived or failed",
                    "status",
                ));
            }
            value
        }
        None => existing.status,
    };
    let timestamp = now();
    let mut tx = state.pool.begin().await?;
    let sql = format!(
        "UPDATE sessions SET title = ?1, status = ?2, updated_at = ?3, version = version + 1 WHERE id = ?4 RETURNING {SESSION_COLUMNS}"
    );
    let updated: SessionRow = sqlx::query_as(&sql)
        .bind(&title)
        .bind(&status)
        .bind(timestamp)
        .bind(&id)
        .fetch_one(&mut *tx)
        .await?;
    let event = insert_event(
        &mut *tx,
        Some(&id),
        None,
        "session.updated",
        &json!({"title": title, "status": status}),
    )
    .await?;
    tx.commit().await?;
    state.bus.publish(&event);
    Ok(Json(updated))
}

#[derive(Debug, Deserialize)]
pub struct EventsQuery {
    pub after_seq: Option<i64>,
    pub limit: Option<i64>,
}

pub async fn get_session_events(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<EventsQuery>,
) -> ApiResult<Json<Vec<DomainEvent>>> {
    load_session(&state.pool, &id).await?;
    let filter = EventFilter {
        session_id: Some(id),
        job_id: None,
    };
    let events = query_events(
        &state.pool,
        &filter,
        query.after_seq.unwrap_or(0).max(0),
        query.limit.unwrap_or(200).clamp(1, 2000),
    )
    .await?;
    Ok(Json(events))
}

pub async fn stream_session_events(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<EventsQuery>,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    load_session(&state.pool, &id).await?;
    let last_event_id = headers.get("last-event-id").and_then(|v| v.to_str().ok());
    let after = parse_after_seq(last_event_id, query.after_seq);
    let filter = EventFilter {
        session_id: Some(id),
        job_id: None,
    };
    Ok(sse_stream(
        state.pool.clone(),
        state.bus.clone(),
        filter,
        after,
    ))
}
