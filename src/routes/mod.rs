pub mod academic;
pub mod auth;
pub mod ppdb_public;

use axum::{Json, http::StatusCode};

pub use crate::dtos::{ErrorBody, ErrorDetail, ErrorResponse, MessageResponse};
use crate::error::AppError;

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
