pub mod academic;
pub mod auth;

use axum::{http::StatusCode, Json};
use serde::Serialize;
use sqlx::types::chrono;
use utoipa::ToSchema;

use crate::errors::AppError;

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageResponse {
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema, Clone)]
pub struct ErrorDetail {
    /// Field/path related to the error.
    pub field: String,
    /// Human-readable issue description.
    pub issue: String,
}

#[derive(Debug, Serialize, ToSchema, Clone)]
pub struct ErrorBody {
    /// Stable machine-readable error code.
    pub code: String,
    /// Human-readable error message.
    pub message: String,
    /// ISO-8601 UTC timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// Trace/correlation ID for server-side debugging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    /// Seconds until the client may retry (rate limiting).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<u64>,
    /// Field-level validation details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<ErrorDetail>>,
}

#[derive(Debug, Serialize, ToSchema, Clone)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

impl ErrorResponse {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            error: ErrorBody {
                code: code.into(),
                message: message.into(),
                timestamp: Some(chrono::Utc::now().to_rfc3339()),
                trace_id: crate::i18n::current_trace_id(),
                retry_after_seconds: None,
                details: None,
            },
        }
    }

    #[allow(dead_code)]
    pub fn with_timestamp(mut self, timestamp: impl Into<String>) -> Self {
        self.error.timestamp = Some(timestamp.into());
        self
    }

    #[allow(dead_code)]
    pub fn with_trace_id(mut self, trace_id: impl Into<String>) -> Self {
        self.error.trace_id = Some(trace_id.into());
        self
    }

    pub fn with_retry_after_seconds(mut self, secs: u64) -> Self {
        self.error.retry_after_seconds = Some(secs);
        self
    }

    pub fn with_details(mut self, details: Vec<ErrorDetail>) -> Self {
        self.error.details = Some(details);
        self
    }
}

/// Convert an `AppError` into a `(StatusCode, Json(ErrorResponse))` response.
///
/// Kept for manual conversions where needed.
#[allow(dead_code)]
pub fn error_to_response(err: AppError) -> (StatusCode, Json<ErrorResponse>) {
    let status = err.status_code();
    (status, Json(err.to_error_response()))
}

/// Legacy string-to-error mapper (kept for compatibility).
#[allow(dead_code)]
pub fn internal_or_bad_request(err: String) -> (StatusCode, Json<ErrorResponse>) {
    let app_err = if err.contains("not found") {
        AppError::not_found(err)
    } else if err.contains("Invalid") || err.contains("incorrect") || err.contains("expired") {
        AppError::unauthorized(err)
    } else if err.contains("disabled") || err.contains("not verified") || err.contains("locked") {
        AppError::forbidden(err)
    } else {
        AppError::bad_request(err)
    };
    let status = app_err.status_code();
    (status, Json(app_err.to_error_response()))
}
