use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, QueryBuilder, Sqlite, Transaction};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::{DomainEvent, insert_event, new_id, now, sha256_hex};
use crate::policy::canonical_arguments;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ApprovalRow {
    pub id: String,
    pub session_id: String,
    pub job_id: Option<String>,
    pub server_name: String,
    pub tool_name: String,
    pub arguments_json: String,
    pub arguments_hash: String,
    pub schema_hash: String,
    pub workspace_scope: String,
    pub status: String,
    pub expires_at: i64,
    pub created_at: i64,
    pub decided_at: Option<i64>,
    pub decision_actor: Option<String>,
}

pub struct ApprovalInput {
    pub session_id: String,
    pub job_id: Option<String>,
    pub server_name: String,
    pub tool_name: String,
    pub arguments: Value,
    pub schema_hash: Option<String>,
    pub workspace_scope: Option<String>,
    pub ttl_seconds: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateApprovalRequest {
    pub session_id: String,
    pub job_id: Option<String>,
    pub server_name: String,
    pub tool_name: String,
    #[serde(default)]
    pub arguments: Option<Value>,
    #[serde(default)]
    pub arguments_json: Option<String>,
    pub schema_hash: Option<String>,
    pub workspace_scope: Option<String>,
    pub ttl_seconds: Option<i64>,
}

pub async fn create_approval_tx(
    state: &AppState,
    tx: &mut Transaction<'_, sqlx::Sqlite>,
    input: ApprovalInput,
) -> ApiResult<(ApprovalRow, DomainEvent)> {
    if input.server_name.trim().is_empty() || input.server_name.len() > 120 {
        return Err(ApiError::validation(
            "server_name must be 1..120 characters",
            "server_name",
        ));
    }
    if input.tool_name.trim().is_empty() || input.tool_name.len() > 120 {
        return Err(ApiError::validation(
            "tool_name must be 1..120 characters",
            "tool_name",
        ));
    }
    let schema_hash = input
        .schema_hash
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "mna-builtin-v1".to_string());
    if schema_hash.len() > 128 {
        return Err(ApiError::validation(
            "schema_hash must be at most 128 characters",
            "schema_hash",
        ));
    }
    let workspace_scope = input
        .workspace_scope
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| state.config.project_root.to_string_lossy().to_string());
    if workspace_scope.len() > 1000 {
        return Err(ApiError::validation(
            "workspace_scope must be at most 1000 characters",
            "workspace_scope",
        ));
    }
    if !input.arguments.is_object() {
        return Err(ApiError::validation(
            "arguments must be a JSON object",
            "arguments",
        ));
    }
    let session_exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM sessions WHERE id = ?1")
            .bind(&input.session_id)
            .fetch_optional(&mut **tx)
            .await?;
    if session_exists.is_none() {
        return Err(ApiError::not_found(
            "session_not_found",
            "Session does not exist.",
        ));
    }
    if let Some(job_id) = &input.job_id {
        let job_exists: Option<String> = sqlx::query_scalar("SELECT id FROM jobs WHERE id = ?1")
            .bind(job_id)
            .fetch_optional(&mut **tx)
            .await?;
        if job_exists.is_none() {
            return Err(ApiError::not_found("job_not_found", "Job does not exist."));
        }
    }

    let canonical = canonical_arguments(&input.arguments);
    let ttl = input.ttl_seconds.unwrap_or(300).clamp(10, 3600);
    let created_at = now();
    let expires_at = created_at + ttl;
    let approval_id = new_id();
    let row: ApprovalRow = sqlx::query_as(
        "INSERT INTO approvals \
         (id, session_id, job_id, server_name, tool_name, arguments_json, arguments_hash, schema_hash, workspace_scope, status, expires_at, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'pending', ?10, ?11) \
         RETURNING id, session_id, job_id, server_name, tool_name, arguments_json, arguments_hash, schema_hash, workspace_scope, status, expires_at, created_at, decided_at, decision_actor",
    )
    .bind(&approval_id)
    .bind(&input.session_id)
    .bind(&input.job_id)
    .bind(&input.server_name)
    .bind(&input.tool_name)
    .bind(&canonical.json)
    .bind(&canonical.hash)
    .bind(&schema_hash)
    .bind(&workspace_scope)
    .bind(expires_at)
    .bind(created_at)
    .fetch_one(&mut **tx)
    .await?;

    let event = insert_event(
        &mut **tx,
        Some(&input.session_id),
        input.job_id.as_deref(),
        "approval.required",
        &json!({
            "approval_id": approval_id,
            "server_name": input.server_name,
            "tool_name": input.tool_name,
            "arguments_hash": canonical.hash,
            "workspace_scope": workspace_scope,
            "expires_at": expires_at,
        }),
    )
    .await?;
    Ok((row, event))
}

pub async fn create_approval(
    State(state): State<AppState>,
    Json(request): Json<CreateApprovalRequest>,
) -> ApiResult<(StatusCode, Json<ApprovalRow>)> {
    let arguments = match (request.arguments, request.arguments_json) {
        (Some(value), _) => value,
        (None, Some(raw)) => serde_json::from_str(&raw).map_err(|_| {
            ApiError::validation("arguments_json must be valid JSON", "arguments_json")
        })?,
        (None, None) => return Err(ApiError::validation("arguments is required", "arguments")),
    };
    let input = ApprovalInput {
        session_id: request.session_id,
        job_id: request.job_id,
        server_name: request.server_name,
        tool_name: request.tool_name,
        arguments,
        schema_hash: request.schema_hash,
        workspace_scope: request.workspace_scope,
        ttl_seconds: request.ttl_seconds,
    };
    let mut tx = state.pool.begin().await?;
    let (row, event) = create_approval_tx(&state, &mut tx, input).await?;
    tx.commit().await?;
    state.bus.publish(&event);
    Ok((StatusCode::CREATED, Json(row)))
}

#[derive(Debug, Default, Deserialize)]
pub struct ApprovalQuery {
    pub session_id: Option<String>,
    pub job_id: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
}

pub async fn list_approvals(
    State(state): State<AppState>,
    Query(query): Query<ApprovalQuery>,
) -> ApiResult<Json<Vec<ApprovalRow>>> {
    let limit = query.limit.unwrap_or(100).clamp(1, 500);
    let mut builder: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT id, session_id, job_id, server_name, tool_name, arguments_json, arguments_hash, schema_hash, workspace_scope, status, expires_at, created_at, decided_at, decision_actor FROM approvals WHERE 1 = 1",
    );
    if let Some(session) = &query.session_id {
        builder.push(" AND session_id = ").push_bind(session);
    }
    if let Some(job) = &query.job_id {
        builder.push(" AND job_id = ").push_bind(job);
    }
    if let Some(status) = &query.status {
        builder.push(" AND status = ").push_bind(status);
    }
    builder
        .push(" ORDER BY created_at DESC LIMIT ")
        .push_bind(limit);
    let rows: Vec<ApprovalRow> = builder.build_query_as().fetch_all(&state.pool).await?;
    Ok(Json(rows))
}

pub async fn get_approval(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<ApprovalRow>> {
    let row: Option<ApprovalRow> = sqlx::query_as(
        "SELECT id, session_id, job_id, server_name, tool_name, arguments_json, arguments_hash, schema_hash, workspace_scope, status, expires_at, created_at, decided_at, decision_actor FROM approvals WHERE id = ?1",
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?;
    row.map(Json)
        .ok_or_else(|| ApiError::not_found("approval_not_found", "Approval does not exist."))
}

#[derive(Debug, Deserialize)]
pub struct DecideApprovalRequest {
    pub decision: String,
    pub actor: Option<String>,
    pub arguments_hash: Option<String>,
}

pub async fn decide_approval(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<DecideApprovalRequest>,
) -> ApiResult<Json<Value>> {
    let decision = match request.decision.trim().to_lowercase().as_str() {
        "approved" | "approve" => "approved",
        "rejected" | "reject" => "rejected",
        _ => {
            return Err(ApiError::validation(
                "decision must be 'approved' or 'rejected'",
                "decision",
            ));
        }
    };
    let actor = request
        .actor
        .unwrap_or_else(|| "local-user".to_string())
        .trim()
        .to_string();
    if actor.is_empty() || actor.len() > 64 {
        return Err(ApiError::validation(
            "actor must be 1..64 characters",
            "actor",
        ));
    }

    let mut tx = state.pool.begin().await?;
    let existing: Option<ApprovalRow> = sqlx::query_as(
        "SELECT id, session_id, job_id, server_name, tool_name, arguments_json, arguments_hash, schema_hash, workspace_scope, status, expires_at, created_at, decided_at, decision_actor FROM approvals WHERE id = ?1",
    )
    .bind(&id)
    .fetch_optional(&mut *tx)
    .await?;
    let approval = existing
        .ok_or_else(|| ApiError::not_found("approval_not_found", "Approval does not exist."))?;

    if approval.status != "pending" {
        return Err(ApiError::conflict(
            "approval_already_decided",
            format!(
                "Approval is already '{}' and cannot be decided again.",
                approval.status
            ),
        ));
    }
    let decided_at = now();
    if approval.expires_at <= decided_at {
        sqlx::query("UPDATE approvals SET status = 'expired' WHERE id = ?1 AND status = 'pending'")
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        let event = insert_event(
            &mut *tx,
            Some(&approval.session_id),
            approval.job_id.as_deref(),
            "approval.expired",
            &json!({"approval_id": id}),
        )
        .await?;
        tx.commit().await?;
        state.bus.publish(&event);
        return Err(ApiError::gone(
            "approval_expired",
            "Approval has expired and can no longer be decided.",
        ));
    }
    if let Some(provided_hash) = &request.arguments_hash
        && provided_hash != &approval.arguments_hash
    {
        return Err(ApiError::conflict(
            "approval_arguments_mismatch",
            "The supplied arguments hash does not match the approved arguments.",
        ));
    }

    let updated = sqlx::query(
        "UPDATE approvals SET status = ?1, decided_at = ?2, decision_actor = ?3 \
         WHERE id = ?4 AND status = 'pending' AND expires_at > ?2 AND arguments_hash = ?5",
    )
    .bind(decision)
    .bind(decided_at)
    .bind(&actor)
    .bind(&id)
    .bind(&approval.arguments_hash)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() != 1 {
        return Err(ApiError::conflict(
            "approval_conflict",
            "Approval state changed concurrently; reload and retry.",
        ));
    }

    let mut events: Vec<DomainEvent> = Vec::new();
    events.push(
        insert_event(
            &mut *tx,
            Some(&approval.session_id),
            approval.job_id.as_deref(),
            "approval.decided",
            &json!({
                "approval_id": id,
                "decision": decision,
                "actor": actor,
                "arguments_hash": approval.arguments_hash,
            }),
        )
        .await?,
    );

    let mut job_resumed = false;
    if let Some(job_id) = &approval.job_id {
        #[derive(FromRow)]
        struct JobLite {
            status: String,
            checkpoint_json: Option<String>,
        }
        let job: Option<JobLite> =
            sqlx::query_as("SELECT status, checkpoint_json FROM jobs WHERE id = ?1")
                .bind(job_id)
                .fetch_optional(&mut *tx)
                .await?;
        if let Some(job) = job {
            let awaiting = job
                .checkpoint_json
                .as_deref()
                .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
                .and_then(|value| {
                    value
                        .get("awaiting_approval_id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                });
            let awaiting_this = awaiting.as_deref() == Some(id.as_str());
            if job.status == "paused" && awaiting_this {
                if decision == "approved" {
                    sqlx::query(
                        "UPDATE jobs SET status = 'queued', next_run_at = ?1, lease_owner = NULL, lease_expires_at = NULL, updated_at = ?1, version = version + 1 WHERE id = ?2",
                    )
                    .bind(decided_at)
                    .bind(job_id)
                    .execute(&mut *tx)
                    .await?;
                    events.push(
                        insert_event(
                            &mut *tx,
                            Some(&approval.session_id),
                            Some(job_id),
                            "job.resumed",
                            &json!({"approval_id": id, "reason": "approval_granted"}),
                        )
                        .await?,
                    );
                    job_resumed = true;
                } else {
                    sqlx::query(
                        "UPDATE jobs SET status = 'cancelled', error = 'approval_rejected', lease_owner = NULL, lease_expires_at = NULL, updated_at = ?1, version = version + 1 WHERE id = ?2",
                    )
                    .bind(decided_at)
                    .bind(job_id)
                    .execute(&mut *tx)
                    .await?;
                    events.push(
                        insert_event(
                            &mut *tx,
                            Some(&approval.session_id),
                            Some(job_id),
                            "job.cancelled",
                            &json!({"approval_id": id, "reason": "approval_rejected"}),
                        )
                        .await?,
                    );
                }
            }
        }
    }

    tx.commit().await?;
    for event in &events {
        state.bus.publish(event);
    }
    Ok(Json(json!({
        "approval_id": id,
        "status": decision,
        "decided_at": decided_at,
        "decision_actor": actor,
        "job_resumed": job_resumed,
    })))
}

pub fn hash_arguments(arguments: &Value) -> String {
    sha256_hex(&canonical_arguments(arguments).json)
}
