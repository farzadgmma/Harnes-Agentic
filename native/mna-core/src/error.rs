use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

/// Structured API error that renders as RFC 9457 `application/problem+json`.
/// Boxed optional fields keep the `Err` variant small for clippy and hot paths.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub title: Box<str>,
    pub detail: String,
    pub retryable: bool,
    pub details: Option<Box<Value>>,
    pub field_errors: Option<Box<Value>>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &str, detail: impl Into<String>) -> Self {
        Self {
            status,
            code: code.to_string(),
            title: status.canonical_reason().unwrap_or("Error").into(),
            detail: detail.into(),
            retryable: status.is_server_error(),
            details: None,
            field_errors: None,
        }
    }

    pub fn bad_request(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad_request", detail)
    }

    pub fn validation(detail: impl Into<String>, field: &str) -> Self {
        let mut err = Self::new(StatusCode::BAD_REQUEST, "validation_error", detail);
        err.field_errors = Some(Box::new(json!({ field: "invalid" })));
        err
    }

    pub fn unauthorized(detail: impl Into<String>) -> Self {
        let mut err = Self::new(StatusCode::UNAUTHORIZED, "unauthorized", detail);
        err.retryable = false;
        err
    }

    pub fn forbidden(code: &str, detail: impl Into<String>) -> Self {
        let mut err = Self::new(StatusCode::FORBIDDEN, code, detail);
        err.retryable = false;
        err
    }

    pub fn not_found(code: &str, detail: impl Into<String>) -> Self {
        let mut err = Self::new(StatusCode::NOT_FOUND, code, detail);
        err.retryable = false;
        err
    }

    pub fn conflict(code: &str, detail: impl Into<String>) -> Self {
        let mut err = Self::new(StatusCode::CONFLICT, code, detail);
        err.retryable = false;
        err
    }

    pub fn gone(code: &str, detail: impl Into<String>) -> Self {
        let mut err = Self::new(StatusCode::GONE, code, detail);
        err.retryable = false;
        err
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal_error", detail)
    }

    pub fn runtime(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_GATEWAY, "runtime_error", detail)
    }

    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(Box::new(details));
        self
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}): {}", self.code, self.status, self.detail)
    }
}

impl std::error::Error for ApiError {}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let trace_id = uuid::Uuid::new_v4().to_string();
        let mut body = json!({
            "type": format!("https://mna.studio/problems/{}", self.code),
            "title": self.title.as_ref(),
            "status": self.status.as_u16(),
            "detail": self.detail,
            "code": self.code,
            "trace_id": trace_id,
            "retryable": self.retryable,
        });
        if let Some(details) = self.details {
            body["details"] = *details;
        }
        if let Some(field_errors) = self.field_errors {
            body["field_errors"] = *field_errors;
        }
        (
            self.status,
            [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
            Json(body),
        )
            .into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        tracing::error!(error = %err, "database operation failed");
        Self::internal("A database operation failed. See server logs for trace details.")
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(err: reqwest::Error) -> Self {
        tracing::warn!(error = %err, "runtime request failed");
        Self::runtime(
            "The local inference runtime could not be reached or returned an invalid response.",
        )
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(err: serde_json::Error) -> Self {
        tracing::warn!(error = %err, "json processing failed");
        Self::internal("Stored or generated JSON could not be processed.")
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
