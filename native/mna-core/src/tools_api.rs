use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::approvals::{ApprovalInput, ApprovalRow, create_approval_tx};
use crate::error::{ApiError, ApiResult};
use crate::events::now;
use crate::jobs::load_job;
use crate::policy::{self, canonical_arguments};
use crate::sessions::load_session;
use crate::tools::{self, ToolRunResult, validate_tool_call};

#[derive(Debug, Deserialize)]
pub struct ExecuteToolRequest {
    pub tool: String,
    #[serde(default)]
    pub arguments: Option<Value>,
    pub session_id: Option<String>,
    pub job_id: Option<String>,
    pub approval_id: Option<String>,
}

pub async fn execute_tool(
    State(state): State<AppState>,
    Json(request): Json<ExecuteToolRequest>,
) -> ApiResult<Json<Value>> {
    execute_tool_inner(&state, request).await
}

pub async fn execute_tool_inner(
    state: &AppState,
    request: ExecuteToolRequest,
) -> ApiResult<Json<Value>> {
    let state = state.clone();
    let arguments = request.arguments.unwrap_or_else(|| json!({}));
    validate_tool_call(&request.tool, &arguments).map_err(|e| ApiError::validation(e, "tool"))?;
    if let Some(session_id) = &request.session_id {
        load_session(&state.pool, session_id).await?;
    }
    if let Some(job_id) = &request.job_id {
        load_job(&state.pool, job_id).await?;
    }
    let canonical = canonical_arguments(&arguments);

    if let Some(approval_id) = &request.approval_id {
        let approval: Option<ApprovalRow> = sqlx::query_as(
            "SELECT id, session_id, job_id, server_name, tool_name, arguments_json, arguments_hash, schema_hash, workspace_scope, status, expires_at, created_at, decided_at, decision_actor FROM approvals WHERE id = ?1",
        )
        .bind(approval_id)
        .fetch_optional(&state.pool)
        .await?;
        let approval = approval
            .ok_or_else(|| ApiError::not_found("approval_not_found", "Approval does not exist."))?;
        if approval.status != "approved" {
            return Err(ApiError::conflict(
                "approval_not_approved",
                format!(
                    "Approval status is '{}', expected 'approved'.",
                    approval.status
                ),
            ));
        }
        if approval.expires_at <= now() {
            return Err(ApiError::gone(
                "approval_expired",
                "Approval has expired and can no longer authorize execution.",
            ));
        }
        if approval.tool_name != request.tool || approval.arguments_hash != canonical.hash {
            return Err(ApiError::conflict(
                "approval_arguments_mismatch",
                "The tool or arguments do not match the approved request.",
            ));
        }
        if let Some(session_id) = &request.session_id
            && &approval.session_id != session_id
        {
            return Err(ApiError::conflict(
                "approval_scope_mismatch",
                "Approval belongs to a different session.",
            ));
        }
    }

    let result = tools::execute_with_policy(
        &state,
        &request.tool,
        &arguments,
        request.session_id.as_deref(),
        request.job_id.as_deref(),
        None,
        request.approval_id.as_deref(),
    )
    .await?;

    match result {
        ToolRunResult::Completed { outcome, receipt } => {
            state
                .emit(
                    request.session_id.as_deref(),
                    request.job_id.as_deref(),
                    "tool.executed",
                    json!({
                        "receipt_id": receipt.id,
                        "tool": request.tool,
                        "status": receipt.status,
                        "summary": outcome.summary,
                        "exit_code": receipt.exit_code,
                        "arguments_hash": receipt.arguments_hash,
                        "approval_id": request.approval_id,
                    }),
                )
                .await?;
            Ok(Json(json!({
                "status": "executed",
                "ok": outcome.ok,
                "outcome": outcome,
                "receipt": receipt,
            })))
        }
        ToolRunResult::Denied {
            evaluation,
            receipt,
        } => {
            state
                .emit(
                    request.session_id.as_deref(),
                    request.job_id.as_deref(),
                    "tool.denied",
                    json!({
                        "receipt_id": receipt.id,
                        "tool": request.tool,
                        "rule_id": evaluation.rule_id,
                        "reason": evaluation.reason,
                        "arguments_hash": receipt.arguments_hash,
                    }),
                )
                .await?;
            Err(
                ApiError::forbidden("denied_by_policy", evaluation.reason.clone())
                    .with_details(json!({"policy": evaluation, "receipt": receipt})),
            )
        }
        ToolRunResult::ApprovalRequired => {
            let evaluation =
                policy::evaluate(&state.config.project_root, &request.tool, &arguments);
            let Some(session_id) = request.session_id.clone() else {
                return Err(ApiError::conflict(
                    "approval_required",
                    "Approval is required. Provide session_id so the approval can be bound to a session.",
                )
                .with_details(json!({"policy": evaluation})));
            };
            let mut tx = state.pool.begin().await?;
            let (approval, event) = create_approval_tx(
                &state,
                &mut tx,
                ApprovalInput {
                    session_id,
                    job_id: request.job_id.clone(),
                    server_name: "mna".to_string(),
                    tool_name: request.tool.clone(),
                    arguments: arguments.clone(),
                    schema_hash: Some("mna-builtin-v1".to_string()),
                    workspace_scope: None,
                    ttl_seconds: Some(300),
                },
            )
            .await?;
            tx.commit().await?;
            state.bus.publish(&event);
            Err(ApiError::conflict(
                "approval_required",
                "This tool requires approval. Approve the bound approval and retry with approval_id.",
            )
            .with_details(json!({"approval": approval, "policy": evaluation})))
        }
    }
}
