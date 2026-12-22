use std::time::Duration;

use axum::Json;
use axum::extract::{Query, State};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::db;
use crate::error::{ApiError, ApiResult};
use crate::events::now;

pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "mna-core",
        "version": env!("CARGO_PKG_VERSION"),
        "language": "rust",
        "persistence": "sqlite-wal",
    }))
}

pub async fn database_status(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let version = db::schema_version(&state.pool).await?;
    Ok(Json(json!({
        "schema_version": version,
        "persistence": "sqlite-wal",
        "counts": {
            "sessions": db::count(&state.pool, "sessions").await?,
            "jobs": db::count(&state.pool, "jobs").await?,
            "events": db::count(&state.pool, "events").await?,
            "approvals": db::count(&state.pool, "approvals").await?,
            "tool_receipts": db::count(&state.pool, "tool_receipts").await?,
            "job_checkpoints": db::count(&state.pool, "job_checkpoints").await?,
        }
    })))
}

/// Redacted diagnostics: never includes the control token, runtime API key, or message bodies.
pub async fn diagnostics(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let version = db::schema_version(&state.pool).await?;
    Ok(Json(json!({
        "service": "mna-core",
        "version": env!("CARGO_PKG_VERSION"),
        "language": "rust",
        "persistence": "sqlite-wal",
        "schema_version": version,
        "uptime_seconds": (now() - state.started_at).max(0),
        "worker_id": state.worker_id,
        "auth": "control-token-required",
        "control_token_configured": !state.config.control_token.is_empty(),
        "runtime_base": state.config.runtime_base,
        "runtime_key_configured": !state.config.runtime_key.is_empty(),
        "default_model": state.config.default_model,
        "worker_enabled": state.config.worker_enabled,
        "project_root": state.config.project_root.to_string_lossy(),
        "data_dir": state.config.data_dir.to_string_lossy(),
        "redacted": true,
        "counts": {
            "sessions": db::count(&state.pool, "sessions").await?,
            "jobs": db::count(&state.pool, "jobs").await?,
            "events": db::count(&state.pool, "events").await?,
            "approvals": db::count(&state.pool, "approvals").await?,
            "tool_receipts": db::count(&state.pool, "tool_receipts").await?,
        }
    })))
}

pub async fn runtime_status(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let models_result = state.runtime.list_models().await;
    let (models, error) = match models_result {
        Ok(models) => (models, None),
        Err(err) => (Vec::new(), Some(err.message)),
    };
    // Health probe against the runtime root (strip the /v1 suffix) without mutating anything.
    let base = state.config.runtime_base.trim_end_matches('/');
    let root = base.strip_suffix("/v1").unwrap_or(base);
    let health_http_status = state
        .http
        .get(format!("{root}/health"))
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .ok()
        .map(|r| r.status().as_u16());
    Ok(Json(json!({
        "runtime_base": state.config.runtime_base,
        "health_http_status": health_http_status,
        "reachable": health_http_status.is_some() && error.is_none(),
        "models": models,
        "configured_model": state.config.default_model,
        "error": error,
    })))
}

#[derive(Debug, sqlx::FromRow)]
struct RuntimeCapabilityRow {
    runtime_kind: String,
    probed_at: i64,
    reachable: i64,
    models_json: String,
    features_json: String,
    error: Option<String>,
}

fn capability_payload(base_url: &str, row: RuntimeCapabilityRow, cached: bool) -> Json<Value> {
    let models: Value = serde_json::from_str(&row.models_json).unwrap_or_else(|_| json!([]));
    let features: Value = serde_json::from_str(&row.features_json).unwrap_or_else(|_| json!({}));
    Json(json!({
        "runtime_kind": row.runtime_kind,
        "runtime_base": base_url,
        "reachable": row.reachable != 0,
        "models": models,
        "features": features,
        "error": row.error,
        "probed_at": row.probed_at,
        "cached": cached,
    }))
}

/// Reports the observed model-list reachability and caches adapter declarations.
/// This endpoint does not issue a chat or embedding request and never starts a runtime.
pub async fn runtime_capabilities(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    const CACHE_TTL_SECONDS: i64 = 30;
    let base_url = state.config.runtime_base.as_str();
    let current_time = now();
    let cached: Option<RuntimeCapabilityRow> = sqlx::query_as(
        "SELECT runtime_kind, probed_at, reachable, models_json, features_json, error \
         FROM runtime_capabilities WHERE base_url = ?1",
    )
    .bind(base_url)
    .fetch_optional(&state.pool)
    .await?;
    if let Some(row) = cached
        && current_time.saturating_sub(row.probed_at) < CACHE_TTL_SECONDS
    {
        return Ok(capability_payload(base_url, row, true));
    }

    let (models, reachable, error) = match state.runtime.list_models().await {
        Ok(models) => (models, true, None),
        Err(err) => {
            tracing::warn!(error = %err, "runtime capability model-list probe failed");
            (
                Vec::new(),
                false,
                Some("Runtime model-list probe failed.".to_string()),
            )
        }
    };
    let features = json!({
        "adapter": {
            "chat_completions": true,
            "chat_stream": true,
            "embeddings": true,
        },
        "runtime_feature_probe": "not_performed",
    });
    let models_json = serde_json::to_string(&models)?;
    let features_json = features.to_string();
    sqlx::query(
        "INSERT INTO runtime_capabilities (base_url, runtime_kind, probed_at, reachable, models_json, features_json, error) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
         ON CONFLICT(base_url) DO UPDATE SET runtime_kind = excluded.runtime_kind, probed_at = excluded.probed_at, \
         reachable = excluded.reachable, models_json = excluded.models_json, features_json = excluded.features_json, error = excluded.error",
    )
    .bind(base_url)
    .bind(&state.config.runtime_kind)
    .bind(current_time)
    .bind(if reachable { 1_i64 } else { 0_i64 })
    .bind(models_json)
    .bind(features_json)
    .bind(&error)
    .execute(&state.pool)
    .await?;
    let row = RuntimeCapabilityRow {
        runtime_kind: state.config.runtime_kind.clone(),
        probed_at: current_time,
        reachable: if reachable { 1 } else { 0 },
        models_json: serde_json::to_string(&models)?,
        features_json: features.to_string(),
        error,
    };
    Ok(capability_payload(base_url, row, false))
}

#[derive(Debug, Deserialize)]
pub struct PolicyEvaluateRequest {
    pub tool: String,
    #[serde(default)]
    pub arguments: Option<Value>,
    pub target: Option<String>,
    pub command: Option<String>,
}

pub async fn policy_evaluate(
    State(state): State<AppState>,
    Json(request): Json<PolicyEvaluateRequest>,
) -> ApiResult<Json<crate::policy::PolicyEvaluation>> {
    if request.tool.trim().is_empty() {
        return Err(ApiError::validation("tool is required", "tool"));
    }
    let arguments = match (request.arguments, request.command, request.target) {
        (Some(value), _, _) => value,
        (None, Some(command), _) => json!({"command": command}),
        (None, None, Some(target)) => json!({"path": target}),
        (None, None, None) => json!({}),
    };
    let evaluation = crate::policy::evaluate(&state.config.project_root, &request.tool, &arguments);
    Ok(Json(evaluation))
}

pub async fn list_tools() -> Json<Value> {
    Json(json!({"tools": crate::tools::descriptors()}))
}

#[derive(Debug, Deserialize)]
pub struct ReceiptsQuery {
    pub session_id: Option<String>,
    pub job_id: Option<String>,
    pub limit: Option<i64>,
}

pub async fn list_receipts(
    State(state): State<AppState>,
    Query(query): Query<ReceiptsQuery>,
) -> ApiResult<Json<Vec<crate::tools::ReceiptRow>>> {
    let rows = crate::tools::list_receipts(
        &state.pool,
        query.session_id.as_deref(),
        query.job_id.as_deref(),
        query.limit.unwrap_or(100),
    )
    .await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct GlobalEventsQuery {
    pub after_seq: Option<i64>,
    pub session_id: Option<String>,
    pub job_id: Option<String>,
    pub limit: Option<i64>,
}

pub async fn list_events(
    State(state): State<AppState>,
    Query(query): Query<GlobalEventsQuery>,
) -> ApiResult<Json<Vec<crate::events::DomainEvent>>> {
    let filter = crate::events::EventFilter {
        session_id: query.session_id,
        job_id: query.job_id,
    };
    let events = crate::events::query_events(
        &state.pool,
        &filter,
        query.after_seq.unwrap_or(0).max(0),
        query.limit.unwrap_or(200).clamp(1, 2000),
    )
    .await?;
    Ok(Json(events))
}

pub async fn stream_events(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(query): Query<GlobalEventsQuery>,
) -> ApiResult<
    axum::response::sse::Sse<
        impl futures_util::Stream<Item = Result<axum::response::sse::Event, std::convert::Infallible>>,
    >,
> {
    let last_event_id = headers.get("last-event-id").and_then(|v| v.to_str().ok());
    let after = crate::events::parse_after_seq(last_event_id, query.after_seq);
    let filter = crate::events::EventFilter {
        session_id: query.session_id,
        job_id: query.job_id,
    };
    Ok(crate::events::sse_stream(
        state.pool.clone(),
        state.bus.clone(),
        filter,
        after,
    ))
}
