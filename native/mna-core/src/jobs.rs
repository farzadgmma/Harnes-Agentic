use std::convert::Infallible;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event as SseEvent, Sse};
use futures_util::Stream;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{FromRow, QueryBuilder, Sqlite};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::{
    DomainEvent, EventFilter, insert_event, new_id, now, parse_after_seq, query_events, sse_stream,
};

#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct JobRow {
    pub id: String,
    pub session_id: Option<String>,
    pub name: String,
    pub status: String,
    pub kind: String,
    pub input_json: String,
    pub result_json: Option<String>,
    pub error: Option<String>,
    pub attempts: i64,
    pub version: i64,
    pub lease_owner: Option<String>,
    pub lease_expires_at: Option<i64>,
    pub heartbeat_at: Option<i64>,
    pub checkpoint_json: Option<String>,
    pub max_attempts: i64,
    pub next_run_at: Option<i64>,
    pub cancel_requested: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

pub const JOB_COLUMNS: &str = "id, session_id, name, status, kind, input_json, result_json, error, attempts, version, lease_owner, lease_expires_at, heartbeat_at, checkpoint_json, max_attempts, next_run_at, cancel_requested, created_at, updated_at";

pub async fn load_job(pool: &sqlx::SqlitePool, id: &str) -> ApiResult<JobRow> {
    let sql = format!("SELECT {JOB_COLUMNS} FROM jobs WHERE id = ?1");
    let row: Option<JobRow> = sqlx::query_as(&sql).bind(id).fetch_optional(pool).await?;
    row.ok_or_else(|| ApiError::not_found("job_not_found", "Job does not exist."))
}

pub fn transition_allowed(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("queued", "running")
            | ("queued", "cancelled")
            | ("queued", "failed")
            | ("running", "paused")
            | ("running", "succeeded")
            | ("running", "failed")
            | ("running", "cancelled")
            | ("paused", "queued")
            | ("paused", "cancelled")
            | ("paused", "running")
            | ("paused", "failed")
            | ("failed", "queued")
    )
}

#[derive(Debug, Deserialize)]
pub struct CreateJobRequest {
    pub name: Option<String>,
    pub session_id: Option<String>,
    #[serde(default)]
    pub input: Option<Value>,
    pub kind: Option<String>,
    pub max_attempts: Option<i64>,
}

pub async fn create_job(
    State(state): State<AppState>,
    Json(request): Json<CreateJobRequest>,
) -> ApiResult<(StatusCode, Json<JobRow>)> {
    let name = request
        .name
        .unwrap_or_else(|| "Job".to_string())
        .trim()
        .to_string();
    let len = name.chars().count();
    if !(1..=240).contains(&len) {
        return Err(ApiError::validation(
            "name must be 1..240 characters",
            "name",
        ));
    }
    let kind = request.kind.unwrap_or_else(|| "generic".to_string());
    if kind.is_empty() || kind.len() > 64 {
        return Err(ApiError::validation(
            "kind must be 1..64 characters",
            "kind",
        ));
    }
    let input = request.input.unwrap_or_else(|| json!({}));
    if !input.is_object() {
        return Err(ApiError::validation("input must be a JSON object", "input"));
    }
    let max_attempts = request.max_attempts.unwrap_or(3).clamp(1, 10);
    let mut tx = state.pool.begin().await?;
    if let Some(session_id) = &request.session_id {
        let exists: Option<String> = sqlx::query_scalar("SELECT id FROM sessions WHERE id = ?1")
            .bind(session_id)
            .fetch_optional(&mut *tx)
            .await?;
        if exists.is_none() {
            return Err(ApiError::not_found(
                "session_not_found",
                "Session does not exist.",
            ));
        }
    }
    let id = new_id();
    let timestamp = now();
    let sql = format!(
        "INSERT INTO jobs (id, session_id, name, status, kind, input_json, attempts, version, max_attempts, created_at, updated_at) \
         VALUES (?1, ?2, ?3, 'queued', ?4, ?5, 0, 1, ?6, ?7, ?7) RETURNING {JOB_COLUMNS}"
    );
    let job: JobRow = sqlx::query_as(&sql)
        .bind(&id)
        .bind(&request.session_id)
        .bind(&name)
        .bind(&kind)
        .bind(input.to_string())
        .bind(max_attempts)
        .bind(timestamp)
        .fetch_one(&mut *tx)
        .await?;
    let event = insert_event(
        &mut *tx,
        request.session_id.as_deref(),
        Some(&id),
        "job.queued",
        &json!({"name": name, "kind": kind}),
    )
    .await?;
    tx.commit().await?;
    state.bus.publish(&event);
    Ok((StatusCode::CREATED, Json(job)))
}

pub async fn get_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<JobRow>> {
    Ok(Json(load_job(&state.pool, &id).await?))
}

#[derive(Debug, Default, Deserialize)]
pub struct JobListQuery {
    pub session_id: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
}

pub async fn list_jobs(
    State(state): State<AppState>,
    Query(query): Query<JobListQuery>,
) -> ApiResult<Json<Vec<JobRow>>> {
    let limit = query.limit.unwrap_or(100).clamp(1, 500);
    let mut builder: QueryBuilder<Sqlite> =
        QueryBuilder::new(format!("SELECT {JOB_COLUMNS} FROM jobs WHERE 1 = 1"));
    if let Some(session) = &query.session_id {
        builder.push(" AND session_id = ").push_bind(session);
    }
    if let Some(status) = &query.status {
        builder.push(" AND status = ").push_bind(status);
    }
    builder
        .push(" ORDER BY updated_at DESC LIMIT ")
        .push_bind(limit);
    let rows: Vec<JobRow> = builder.build_query_as().fetch_all(&state.pool).await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct TransitionJobRequest {
    pub to: String,
    pub expected_version: Option<i64>,
}

pub async fn transition_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<TransitionJobRequest>,
) -> ApiResult<Json<JobRow>> {
    let to = request.to.trim().to_string();
    if !matches!(
        to.as_str(),
        "queued" | "running" | "paused" | "succeeded" | "failed" | "cancelled"
    ) {
        return Err(ApiError::validation("unknown target status", "to"));
    }
    let mut tx = state.pool.begin().await?;
    let sql = format!("SELECT {JOB_COLUMNS} FROM jobs WHERE id = ?1");
    let job: Option<JobRow> = sqlx::query_as(&sql)
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;
    let job = job.ok_or_else(|| ApiError::not_found("job_not_found", "Job does not exist."))?;
    if let Some(expected) = request.expected_version
        && expected != job.version
    {
        return Err(ApiError::conflict(
            "version_conflict",
            format!(
                "Expected version {expected}, current version is {}.",
                job.version
            ),
        ));
    }
    if !transition_allowed(&job.status, &to) {
        return Err(ApiError::conflict(
            "invalid_transition",
            format!("Cannot transition job from '{}' to '{}'.", job.status, to),
        ));
    }
    let timestamp = now();
    let attempts_delta = if to == "running" { 1 } else { 0 };
    let session_id = job.session_id.clone();
    let update_sql = format!(
        "UPDATE jobs SET status = ?1, attempts = attempts + ?2, updated_at = ?3, version = version + 1 WHERE id = ?4 AND version = ?5 RETURNING {JOB_COLUMNS}"
    );
    let updated: JobRow = sqlx::query_as(&update_sql)
        .bind(&to)
        .bind(attempts_delta)
        .bind(timestamp)
        .bind(&id)
        .bind(job.version)
        .fetch_one(&mut *tx)
        .await?;
    let event = insert_event(
        &mut *tx,
        session_id.as_deref(),
        Some(&id),
        &format!("job.{to}"),
        &json!({"from": job.status, "to": to, "attempts": updated.attempts}),
    )
    .await?;
    tx.commit().await?;
    state.bus.publish(&event);
    Ok(Json(updated))
}

pub async fn cancel_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<JobRow>> {
    let mut tx = state.pool.begin().await?;
    let sql = format!("SELECT {JOB_COLUMNS} FROM jobs WHERE id = ?1");
    let job: Option<JobRow> = sqlx::query_as(&sql)
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;
    let job = job.ok_or_else(|| ApiError::not_found("job_not_found", "Job does not exist."))?;
    if matches!(job.status.as_str(), "succeeded" | "failed" | "cancelled") {
        return Err(ApiError::conflict(
            "job_terminal",
            format!("Job is already '{}'.", job.status),
        ));
    }
    let timestamp = now();
    let mut events = Vec::new();
    let updated_sql = format!(
        "UPDATE jobs SET cancel_requested = 1, updated_at = ?1, version = version + 1 WHERE id = ?2 RETURNING {JOB_COLUMNS}"
    );
    let mut updated: JobRow = sqlx::query_as(&updated_sql)
        .bind(timestamp)
        .bind(&id)
        .fetch_one(&mut *tx)
        .await?;
    if job.status == "queued" || job.status == "paused" {
        let cancel_sql = format!(
            "UPDATE jobs SET status = 'cancelled', lease_owner = NULL, lease_expires_at = NULL, updated_at = ?1, version = version + 1 WHERE id = ?2 RETURNING {JOB_COLUMNS}"
        );
        updated = sqlx::query_as(&cancel_sql)
            .bind(timestamp)
            .bind(&id)
            .fetch_one(&mut *tx)
            .await?;
        events.push(
            insert_event(
                &mut *tx,
                job.session_id.as_deref(),
                Some(&id),
                "job.cancelled",
                &json!({"reason": "cancel_requested"}),
            )
            .await?,
        );
    } else {
        events.push(
            insert_event(
                &mut *tx,
                job.session_id.as_deref(),
                Some(&id),
                "job.cancel_requested",
                &json!({}),
            )
            .await?,
        );
    }
    tx.commit().await?;
    for event in &events {
        state.bus.publish(event);
    }
    Ok(Json(updated))
}

pub async fn get_job_events(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<EventsQuery>,
) -> ApiResult<Json<Vec<DomainEvent>>> {
    load_job(&state.pool, &id).await?;
    let filter = EventFilter {
        session_id: None,
        job_id: Some(id),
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

pub async fn stream_job_events(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<EventsQuery>,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    load_job(&state.pool, &id).await?;
    let last_event_id = headers.get("last-event-id").and_then(|v| v.to_str().ok());
    let after = parse_after_seq(last_event_id, query.after_seq);
    let filter = EventFilter {
        session_id: None,
        job_id: Some(id),
    };
    Ok(sse_stream(
        state.pool.clone(),
        state.bus.clone(),
        filter,
        after,
    ))
}

/// Finalizes a job into a terminal state and appends a domain event atomically.
#[allow(clippy::too_many_arguments)]
pub async fn finalize_job(
    state: &AppState,
    job_id: &str,
    session_id: Option<&str>,
    status: &str,
    result: Option<&Value>,
    error: Option<&str>,
    event_kind: &str,
    payload: &Value,
) -> ApiResult<DomainEvent> {
    let timestamp = now();
    let result_json = result.map(|v| v.to_string());
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE jobs SET status = ?1, result_json = ?2, error = ?3, lease_owner = NULL, lease_expires_at = NULL, updated_at = ?4, version = version + 1 WHERE id = ?5",
    )
    .bind(status)
    .bind(result_json)
    .bind(error)
    .bind(timestamp)
    .bind(job_id)
    .execute(&mut *tx)
    .await?;
    let event = insert_event(&mut *tx, session_id, Some(job_id), event_kind, payload).await?;
    tx.commit().await?;
    state.bus.publish(&event);
    Ok(event)
}

#[derive(Debug, Deserialize)]
pub struct EventsQuery {
    pub after_seq: Option<i64>,
    pub limit: Option<i64>,
}
