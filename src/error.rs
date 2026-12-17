use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::Serialize;
use utoipa::ToSchema;

use crate::dtos::{ErrorDetail, ErrorResponse};

/// Unified error type for the AlurDidik Backend API.
///
/// This centralizes all error handling and ensures consistent error responses
/// across all API endpoints. Implements `IntoResponse` to automatically convert
/// to appropriate HTTP responses with JSON error bodies.
#[derive(Debug)]
#[allow(dead_code)]
pub enum AppError {
    /// 400 Bad Request - invalid input, validation failed, etc.
    BadRequest(String),

    /// 401 Unauthorized - invalid or missing credentials
    Unauthorized(String),

    /// 403 Forbidden - insufficient permissions, account disabled, not verified, locked
    Forbidden(String),

    /// 404 Not Found - resource doesn't exist
    NotFound(String),

    /// 409 Conflict - duplicate entry, constraint violation
    Conflict(String),

    /// 422 Unprocessable Entity - validation failed
    UnprocessableEntity(String),

    /// 500 Internal Server Error - unexpected error
    Internal(String),

    /// Database-specific errors
    Database(String),

    /// Validation errors (with optional field details)
    Validation {
        message: String,
        details: Vec<ErrorDetail>,
    },

    /// Authentication/Authorization errors
    Auth(String),

    /// Password-related errors
    Password(String),

    /// Token-related errors
    Token(String),

    /// Rate limit exceeded
    RateLimit {
        message: String,
        retry_after_seconds: Option<u64>,
    },
}

#[allow(dead_code)]
impl AppError {
    /// Create a `BadRequest` error
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }

    /// Create a `NotFound` error
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    /// Create a `Unauthorized` error
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into())
    }

    /// Create a `Forbidden` error
    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::Forbidden(msg.into())
    }

    /// Create a `Conflict` error
    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }

    /// Create an `UnprocessableEntity` error
    pub fn unprocessable_entity(msg: impl Into<String>) -> Self {
        Self::UnprocessableEntity(msg.into())
    }

    /// Create an `Internal` error
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }

    /// Create a `Database` error
    pub fn database(msg: impl Into<String>) -> Self {
        Self::Database(msg.into())
    }

    /// Create a `Validation` error
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation {
            message: msg.into(),
            details: Vec::new(),
        }
    }

    /// Create a `Validation` error with field details
    pub fn validation_with_details(msg: impl Into<String>, details: Vec<ErrorDetail>) -> Self {
        Self::Validation {
            message: msg.into(),
            details,
        }
    }

    /// Create an `Auth` error
    pub fn auth(msg: impl Into<String>) -> Self {
        Self::Auth(msg.into())
    }

    /// Create a `Password` error
    pub fn password(msg: impl Into<String>) -> Self {
        Self::Password(msg.into())
    }

    /// Create a `Token` error
    pub fn token(msg: impl Into<String>) -> Self {
        Self::Token(msg.into())
    }

    /// Create a `RateLimit` error
    pub fn rate_limit() -> Self {
        let retry_after_seconds = std::env::var("RATE_LIMIT_REFILL_SECS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok());
        let message = match retry_after_seconds {
            Some(secs) => crate::tr!("error.rate_limit_exceeded", seconds = secs),
            None => crate::tr!("error.rate_limit_exceeded_no_window"),
        };
        Self::RateLimit {
            message,
            retry_after_seconds,
        }
    }

    /// Create a `RateLimit` error with an explicit retry window in seconds.
    pub fn rate_limit_with_retry(retry_after_seconds: u64) -> Self {
        let secs = retry_after_seconds.max(1);
        Self::RateLimit {
            message: crate::tr!("error.rate_limit_exceeded", seconds = secs),
            retry_after_seconds: Some(secs),
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::Internal(_) | AppError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Validation { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::Auth(_) => StatusCode::UNAUTHORIZED,
            AppError::Password(_) => StatusCode::BAD_REQUEST,
            AppError::Token(_) => StatusCode::UNAUTHORIZED,
            AppError::RateLimit { .. } => StatusCode::TOO_MANY_REQUESTS,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            AppError::BadRequest(_) => "bad_request",
            AppError::Unauthorized(_) => "unauthorized",
            AppError::Forbidden(_) => "forbidden",
            AppError::NotFound(_) => "resource_not_found",
            AppError::Conflict(_) => "conflict",
            AppError::UnprocessableEntity(_) => "unprocessable_entity",
            AppError::Internal(_) => "internal_server_error",
            AppError::Database(_) => "database_error",
            AppError::Validation { .. } => "validation_error",
            AppError::Auth(_) => "authentication_error",
            AppError::Password(_) => "password_error",
            AppError::Token(_) => "token_error",
            AppError::RateLimit { .. } => "rate_limit_exceeded",
        }
    }

    pub fn message(&self) -> String {
        match self {
            AppError::BadRequest(msg)
            | AppError::Unauthorized(msg)
            | AppError::Forbidden(msg)
            | AppError::NotFound(msg)
            | AppError::Conflict(msg)
            | AppError::UnprocessableEntity(msg)
            | AppError::Internal(msg)
            | AppError::Database(msg)
            | AppError::Auth(msg)
            | AppError::Password(msg)
            | AppError::Token(msg) => localize_message(msg),
            AppError::Validation { message, .. } => localize_message(message),
            AppError::RateLimit { message, .. } => localize_message(message),
        }
    }

    pub fn to_error_response(&self) -> ErrorResponse {
        let mut response = ErrorResponse::new(self.code(), self.message());
        match self {
            AppError::Validation { details, .. } if !details.is_empty() => {
                response = response.with_details(details.clone());
            }
            AppError::RateLimit {
                retry_after_seconds: Some(secs),
                ..
            } => {
                response = response.with_retry_after_seconds(*secs);
            }
            _ => {}
        }
        response
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message())
    }
}

fn localize_message(msg: &str) -> String {
    // Convention: plain i18n key => translate; otherwise treat as literal text.
    // Also map a few built-in service messages to keys.
    match msg {
        "Service temporarily unavailable" => return crate::tr!("error.service_unavailable"),
        "Rate limiter state poisoned" => return crate::tr!("error.rate_limiter_state_poisoned"),
        _ => {}
    }

    if looks_like_i18n_key(msg) {
        crate::i18n::t(msg)
    } else {
        msg.to_string()
    }
}

fn looks_like_i18n_key(msg: &str) -> bool {
    !msg.is_empty()
        && msg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
        && msg.contains('.')
}

impl From<String> for AppError {
    fn from(s: String) -> Self {
        classify_message_error(&s)
    }
}

impl From<&str> for AppError {
    fn from(s: &str) -> Self {
        classify_message_error(s)
    }
}

fn classify_message_error(msg: &str) -> AppError {
    let lower = msg.to_lowercase();

    // Prefer stable i18n keys when available.
    if lower.contains("not_found") || lower.contains("not found") {
        return AppError::NotFound(msg.to_string());
    }
    if lower.contains("invalid_credentials")
        || lower.contains("invalid credentials")
        || lower.contains("invalid_or_expired")
        || lower.contains("invalid or expired")
        || lower.contains("unauthorized")
        || lower.contains("missing or invalid authorization")
        || lower.contains("current_password_incorrect")
        || lower.contains("incorrect")
        || (lower.contains("token")
            && (lower.contains("invalid")
                || lower.contains("expired")
                || lower.contains("missing")))
    {
        return AppError::Unauthorized(msg.to_string());
    }
    if lower.contains("forbidden")
        || lower.contains("admin role is required")
        || lower.contains("not_verified")
        || lower.contains("not verified")
        || lower.contains("disabled")
        || lower.contains("locked")
        || lower.contains("already verified")
    {
        return AppError::Forbidden(msg.to_string());
    }
    if lower.contains("already exists")
        || lower.contains("conflict")
        || lower.contains("duplicate")
        || lower.contains("reuse recent passwords")
    {
        return AppError::Conflict(msg.to_string());
    }

    AppError::BadRequest(msg.to_string())
}

impl std::error::Error for AppError {}

/// OpenAPI schema representation for API errors.
/// Registered in OpenAPI components as `AppError` for documentation generation.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = AppError, example = json!({
    "error": {
        "code": "resource_not_found",
        "message": "No order found with ID 'ord_99481'.",
        "timestamp": "2026-12-16T00:29:00Z"
    }
}))]
pub struct AppErrorSchema {
    pub error: AppErrorBodySchema,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AppErrorBodySchema {
    /// Stable machine-readable error code.
    #[schema(example = "resource_not_found")]
    pub code: String,
    /// Human-readable message.
    #[schema(example = "No order found with ID 'ord_99481'.")]
    pub message: String,
    /// ISO-8601 UTC timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "2026-12-16T00:29:00Z")]
    pub timestamp: Option<String>,
    /// Trace/correlation ID for server-side debugging.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "err_7721c9d0")]
    pub trace_id: Option<String>,
    /// Retry hint in seconds (rate limits).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = 42)]
    pub retry_after_seconds: Option<u64>,
    /// Validation details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<ErrorDetailSchema>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorDetailSchema {
    #[schema(example = "email")]
    pub field: String,
    #[schema(example = "Invalid email format")]
    pub issue: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = self.status_code();
        let retry_after = match &self {
            AppError::RateLimit {
                retry_after_seconds,
                ..
            } => *retry_after_seconds,
            _ => None,
        };

        let body = self.to_error_response();

        // Connect AppError -> tracing/logging pipeline (bridged through log facade).
        crate::logging::log_app_error(
            body.error.code.as_str(),
            status.as_u16(),
            body.error.message.as_str(),
            body.error.trace_id.as_deref(),
        );

        let mut response = (status, axum::Json(body)).into_response();

        // Propagate request ID as trace_id hint if present (middleware sets header).
        // (We can't read request extensions here, but clients can use X-Request-ID header.)
        if status == StatusCode::TOO_MANY_REQUESTS
            && let Some(secs) = retry_after
            && let Ok(value) = axum::http::HeaderValue::from_str(&secs.to_string())
        {
            response
                .headers_mut()
                .insert(axum::http::header::RETRY_AFTER, value);
        }

        response
    }
}
