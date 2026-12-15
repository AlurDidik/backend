pub mod academic;
pub mod auth;

use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageResponse {
    pub message: String,
}

pub fn internal_or_bad_request(err: String) -> impl IntoResponse {
    let status = if err.contains("not found") {
        StatusCode::NOT_FOUND
    } else if err.contains("Invalid") || err.contains("incorrect") || err.contains("expired") {
        StatusCode::UNAUTHORIZED
    } else if err.contains("disabled") || err.contains("not verified") || err.contains("locked") {
        StatusCode::FORBIDDEN
    } else {
        StatusCode::BAD_REQUEST
    };
    (status, Json(ErrorResponse { error: err }))
}
