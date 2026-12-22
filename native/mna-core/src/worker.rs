use std::time::Duration;

use serde_json::json;

use crate::AppState;
use crate::agent;
use crate::error::ApiResult;
use crate::events::{insert_event, now};
use crate::jobs::{JOB_COLUMNS, JobRow, finalize_job, load_job};

/// Spawns the durable worker loop. Jobs are claimed with a lease, executed, and
/// stale leases from crashed workers are reclaimed automatically.
pub fn spawn_worker(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        tracing::info!(worker = %state.worker_id, "durable job worker started");
        loop {
            match claim_next_job(&state).await {
                Ok(Some(job)) => {
                    execute_job(&state, job).await;
                }
                Ok(None) => {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
                Err(err) => {
                    tracing::warn!(error = %err, "worker claim failed");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
    })
}

pub async fn claim_next_job(state: &AppState) -> ApiResult<Option<JobRow>> {
    loop {
        let mut tx = state.pool.begin().await?;
        let timestamp = now();
        let select_sql = format!(
            "SELECT {JOB_COLUMNS} FROM jobs \
             WHERE (status = 'queued' AND (next_run_at IS NULL OR next_run_at <= ?1)) \
                OR (status = 'running' AND (lease_expires_at IS NULL OR lease_expires_at <= ?1)) \
             ORDER BY updated_at ASC LIMIT 1"
        );
        let candidate: Option<JobRow> = sqlx::query_as(&select_sql)
            .bind(timestamp)
            .fetch_optional(&mut *tx)
            .await?;
        let Some(job) = candidate else {
            tx.commit().await?;
            return Ok(None);
        };
        let recovered = job.status == "running";
        let new_attempts = job.attempts + 1;
        if new_attempts > job.max_attempts {
            sqlx::query(
                "UPDATE jobs SET status = 'failed', error = 'max_attempts_exceeded', lease_owner = NULL, lease_expires_at = NULL, updated_at = ?1, version = version + 1 WHERE id = ?2",
            )
            .bind(timestamp)
            .bind(&job.id)
            .execute(&mut *tx)
            .await?;
            let event = insert_event(
                &mut *tx,
                job.session_id.as_deref(),
                Some(&job.id),
                "job.failed",
                &json!({"code": "max_attempts_exceeded", "attempts": job.attempts, "max_attempts": job.max_attempts}),
            )
            .await?;
            tx.commit().await?;
            state.bus.publish(&event);
            continue;
        }
        let lease_until = timestamp + state.config.lease_seconds;
        let update_sql = format!(
            "UPDATE jobs SET status = 'running', lease_owner = ?1, lease_expires_at = ?2, heartbeat_at = ?3, attempts = ?4, next_run_at = NULL, updated_at = ?3, version = version + 1 \
             WHERE id = ?5 AND status = ?6 AND version = ?7 RETURNING {JOB_COLUMNS}"
        );
        let claimed: Option<JobRow> = sqlx::query_as(&update_sql)
            .bind(&state.worker_id)
            .bind(lease_until)
            .bind(timestamp)
            .bind(new_attempts)
            .bind(&job.id)
            .bind(&job.status)
            .bind(job.version)
            .fetch_optional(&mut *tx)
            .await?;
        let Some(claimed) = claimed else {
            tx.rollback().await?;
            continue;
        };
        let event = insert_event(
            &mut *tx,
            claimed.session_id.as_deref(),
            Some(&claimed.id),
            if recovered {
                "job.recovered"
            } else {
                "job.started"
            },
            &json!({"worker": state.worker_id, "attempt": new_attempts, "recovered": recovered}),
        )
        .await?;
        tx.commit().await?;
        state.bus.publish(&event);
        return Ok(Some(claimed));
    }
}

async fn execute_job(state: &AppState, job: JobRow) {
    match job.kind.as_str() {
        "agent" => match agent::run_agent_job(state, &job).await {
            Ok(()) => {}
            Err(message) => handle_runner_error(state, &job, &message).await,
        },
        "noop" => {
            let _ = finalize_job(
                state,
                &job.id,
                job.session_id.as_deref(),
                "succeeded",
                Some(&json!({"ok": true})),
                None,
                "job.succeeded",
                &json!({}),
            )
            .await;
        }
        other => {
            let _ = finalize_job(
                state,
                &job.id,
                job.session_id.as_deref(),
                "failed",
                None,
                Some("unsupported_job_kind"),
                "job.failed",
                &json!({"code": "unsupported_job_kind", "kind": other}),
            )
            .await;
        }
    }
}

async fn handle_runner_error(state: &AppState, job: &JobRow, message: &str) {
    let current = match load_job(&state.pool, &job.id).await {
        Ok(job) => job,
        Err(err) => {
            tracing::warn!(job = %job.id, error = %err, "failed to reload job after runner error");
            return;
        }
    };
    // If the runner already paused/finalized the job, do not override that state.
    if current.status != "running" {
        return;
    }
    let timestamp = now();
    if current.attempts < current.max_attempts {
        let backoff_seconds = 5 * current.attempts;
        let mut tx = match state.pool.begin().await {
            Ok(tx) => tx,
            Err(err) => {
                tracing::warn!(error = %err, "cannot begin retry transaction");
                return;
            }
        };
        let result = sqlx::query(
            "UPDATE jobs SET status = 'queued', next_run_at = ?1, lease_owner = NULL, lease_expires_at = NULL, error = ?2, updated_at = ?3, version = version + 1 WHERE id = ?4",
        )
        .bind(timestamp + backoff_seconds)
        .bind(message)
        .bind(timestamp)
        .bind(&job.id)
        .execute(&mut *tx)
        .await;
        if result.is_ok()
            && let Ok(event) = insert_event(
                &mut *tx,
                current.session_id.as_deref(),
                Some(&job.id),
                "job.retry_scheduled",
                &json!({"attempt": current.attempts, "backoff_seconds": backoff_seconds, "error": message}),
            )
            .await
                && tx.commit().await.is_ok() {
                    state.bus.publish(&event);
                    return;
                }
        tracing::warn!(job = %job.id, "failed to schedule retry");
        return;
    }
    let _ = finalize_job(
        state,
        &job.id,
        current.session_id.as_deref(),
        "failed",
        None,
        Some(message),
        "job.failed",
        &json!({"code": "runner_error", "error": message}),
    )
    .await;
}
