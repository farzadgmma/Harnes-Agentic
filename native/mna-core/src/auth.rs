use axum::extract::{Request, State};
use axum::http::{HeaderMap, header};
use axum::middleware::Next;
use axum::response::Response;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::AppState;
use crate::error::ApiError;

/// Constant-time token comparison over fixed-size digests so length differences do not leak.
pub fn token_matches(expected: &str, provided: &str) -> bool {
    if provided.is_empty() {
        return false;
    }
    let a = Sha256::digest(expected.as_bytes());
    let b = Sha256::digest(provided.as_bytes());
    bool::from(a.ct_eq(&b))
}

pub fn extract_token(headers: &HeaderMap) -> Option<String> {
    if let Some(value) = headers.get(header::AUTHORIZATION)
        && let Ok(text) = value.to_str()
        && let Some(rest) = text
            .strip_prefix("Bearer ")
            .or_else(|| text.strip_prefix("bearer "))
    {
        let trimmed = rest.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(value) = headers.get("x-mna-control-key")
        && let Ok(text) = value.to_str()
    {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(value) = headers.get("x-api-key")
        && let Ok(text) = value.to_str()
    {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// Middleware enforcing local control-token authentication and browser origin policy.
pub async fn require_auth(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if let Some(origin) = request.headers().get(header::ORIGIN) {
        let origin_str = origin.to_str().unwrap_or_default();
        if !state.config.allowed_origins.iter().any(|o| o == origin_str) {
            return Err(ApiError::forbidden(
                "origin_not_allowed",
                "The request origin is not in the configured allowlist.",
            ));
        }
    }
    let Some(token) = extract_token(request.headers()) else {
        return Err(ApiError::unauthorized(
            "Missing control token. Provide 'Authorization: Bearer <token>', 'X-MNA-Control-Key' or 'X-API-Key'.",
        ));
    };
    if !token_matches(&state.config.control_token, &token) {
        return Err(ApiError::unauthorized("The control token is invalid."));
    }
    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_comparison_rejects_wrong_and_empty_tokens() {
        assert!(token_matches("secret-token-123456", "secret-token-123456"));
        assert!(!token_matches("secret-token-123456", "secret-token-123457"));
        assert!(!token_matches("secret-token-123456", ""));
        assert!(!token_matches("secret-token-123456", "short"));
    }
}
