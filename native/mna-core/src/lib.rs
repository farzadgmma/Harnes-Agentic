pub mod agent;
pub mod approvals;
pub mod auth;
pub mod catalog;
pub mod chat;
pub mod compat;
pub mod config;
pub mod db;
pub mod downloads;
pub mod error;
pub mod events;
pub mod jobs;
pub mod mcp;
pub mod policy;
pub mod presets;
pub mod rag;
pub mod runtime;
pub mod sessions;
pub mod system;
pub mod tools;
pub mod tools_api;
pub mod worker;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::{HeaderName, HeaderValue, Method, header};
use axum::middleware;
use axum::routing::{get, post};
use serde_json::Value;
use sqlx::SqlitePool;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use crate::config::Config;
use crate::error::ApiResult;
use crate::events::{DomainEvent, EventBus, insert_event, now};
use crate::runtime::RuntimeAdapter;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Arc<Config>,
    pub http: reqwest::Client,
    pub downloads: Arc<downloads::DownloadManager>,
    pub mcp: Arc<mcp::McpManager>,
    pub runtime: Arc<dyn RuntimeAdapter>,
    pub bus: EventBus,
    pub worker_id: String,
    pub started_at: i64,
}

impl AppState {
    pub fn new(pool: SqlitePool, config: Config, runtime: Arc<dyn RuntimeAdapter>) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let downloads = Arc::new(downloads::DownloadManager::new(http.clone()));
        let mcp = Arc::new(mcp::McpManager::new());
        let worker_id = format!("worker-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
        Self {
            pool,
            config: Arc::new(config),
            http,
            downloads,
            mcp,
            runtime,
            bus: EventBus::new(),
            worker_id,
            started_at: now(),
        }
    }

    /// Persists an event and then broadcasts it to live subscribers.
    pub async fn emit<P: std::borrow::Borrow<Value>>(
        &self,
        session_id: Option<&str>,
        job_id: Option<&str>,
        kind: &str,
        payload: P,
    ) -> ApiResult<DomainEvent> {
        let event = insert_event(&self.pool, session_id, job_id, kind, payload.borrow()).await?;
        self.bus.publish(&event);
        Ok(event)
    }
}

pub fn build_router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/v1/models", get(compat::list_models))
        .route("/v1/chat/completions", post(compat::chat_completions))
        .route("/v1/embeddings", post(compat::embeddings))
        .route("/v1/completions", post(compat::completions))
        .route("/v1/messages", post(compat::messages))
        .route("/v1/responses", post(compat::responses))
        .route("/api/v1/system/health", get(system::health))
        .route("/api/v1/system/database", get(system::database_status))
        .route("/api/v1/system/diagnostics", get(system::diagnostics))
        .route("/api/v1/runtime/status", get(system::runtime_status))
        .route(
            "/api/v1/runtime/capabilities",
            get(system::runtime_capabilities),
        )
        .route("/api/v1/models", get(catalog::list_models))
        .route("/api/v1/models/scan", post(catalog::scan_models))
        .route("/api/v1/models/import", post(catalog::import_models))
        .route("/api/v1/models/estimate", post(catalog::estimate_model))
        .route(
            "/api/v1/models/{id}",
            get(catalog::get_model)
                .patch(catalog::update_model)
                .delete(catalog::delete_model),
        )
        .route(
            "/api/v1/presets",
            get(presets::list_presets).post(presets::create_preset),
        )
        .route(
            "/api/v1/presets/{id}",
            get(presets::get_preset)
                .patch(presets::update_preset)
                .delete(presets::delete_preset),
        )
        .route(
            "/api/v1/rag/documents",
            get(rag::list_documents).post(rag::ingest_document),
        )
        .route(
            "/api/v1/rag/documents/{id}",
            get(rag::get_document).delete(rag::delete_document),
        )
        .route("/api/v1/rag/query", post(rag::query_knowledge))
        .route(
            "/api/v1/downloads",
            get(downloads::list_downloads).post(downloads::create_download),
        )
        .route("/api/v1/downloads/{id}", get(downloads::get_download))
        .route(
            "/api/v1/downloads/{id}/pause",
            post(downloads::pause_download),
        )
        .route(
            "/api/v1/downloads/{id}/resume",
            post(downloads::resume_download),
        )
        .route(
            "/api/v1/downloads/{id}/cancel",
            post(downloads::cancel_download),
        )
        .route(
            "/api/v1/mcp/servers",
            get(mcp::list_servers).post(mcp::create_server),
        )
        .route(
            "/api/v1/mcp/servers/{name}/connect",
            post(mcp::connect_server),
        )
        .route(
            "/api/v1/mcp/servers/{name}/disconnect",
            post(mcp::disconnect_server),
        )
        .route(
            "/api/v1/mcp/servers/{name}",
            axum::routing::delete(mcp::delete_server),
        )
        .route("/api/v1/mcp/tools", get(mcp::list_tools))
        .route("/api/v1/mcp/tools/call", post(mcp::call_tool))
        .route(
            "/api/v1/sessions",
            get(sessions::list_sessions).post(sessions::create_session),
        )
        .route(
            "/api/v1/sessions/{id}",
            get(sessions::get_session).patch(sessions::update_session),
        )
        .route(
            "/api/v1/sessions/{id}/events",
            get(sessions::get_session_events),
        )
        .route(
            "/api/v1/sessions/{id}/events/stream",
            get(sessions::stream_session_events),
        )
        .route("/api/v1/sessions/{id}/chat", post(chat::chat_turn))
        .route(
            "/api/v1/sessions/{id}/chat/stream",
            post(chat::chat_turn_stream),
        )
        .route("/api/v1/jobs", get(jobs::list_jobs).post(jobs::create_job))
        .route("/api/v1/jobs/{id}", get(jobs::get_job))
        .route("/api/v1/jobs/{id}/transition", post(jobs::transition_job))
        .route("/api/v1/jobs/{id}/cancel", post(jobs::cancel_job))
        .route("/api/v1/jobs/{id}/events", get(jobs::get_job_events))
        .route(
            "/api/v1/jobs/{id}/events/stream",
            get(jobs::stream_job_events),
        )
        .route(
            "/api/v1/approvals",
            get(approvals::list_approvals).post(approvals::create_approval),
        )
        .route("/api/v1/approvals/{id}", get(approvals::get_approval))
        .route(
            "/api/v1/approvals/{id}/decision",
            post(approvals::decide_approval),
        )
        .route("/api/v1/policy/evaluate", post(system::policy_evaluate))
        .route("/api/v1/tools", get(system::list_tools))
        .route("/api/v1/tools/execute", post(tools_api::execute_tool))
        .route("/api/v1/receipts", get(system::list_receipts))
        .route("/api/v1/events", get(system::list_events))
        .route("/api/v1/events/stream", get(system::stream_events))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_auth,
        ));

    let origins: Vec<HeaderValue> = state
        .config
        .allowed_origins
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::AUTHORIZATION,
            HeaderName::from_static("x-mna-control-key"),
            HeaderName::from_static("x-api-key"),
            HeaderName::from_static("anthropic-version"),
            HeaderName::from_static("last-event-id"),
        ]);

    Router::new()
        .route("/health", get(system::health))
        .merge(protected)
        .layer(cors)
        .layer(RequestBodyLimitLayer::new(4_000_000))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
