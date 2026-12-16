use axum::http::{header, HeaderMap};

use crate::error::AppError;
use crate::utils::jwt::{verify_access_token, JwtClaims};

pub fn extract_client_context(
    headers: &HeaderMap,
    body_ip: Option<&str>,
    body_ua: Option<&str>,
) -> (Option<String>, Option<String>) {
    let header_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
        });

    let ip = header_ip
        .or_else(|| body_ip.map(str::trim).filter(|s| !s.is_empty()))
        .map(str::to_string);

    let ua = body_ua
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            headers
                .get(header::USER_AGENT)
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .map(str::to_string);

    (ip, ua)
}

pub fn extract_bearer_claims(headers: &HeaderMap) -> Result<JwtClaims, AppError> {
    let auth_header = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let token = auth_header
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::unauthorized("Missing or invalid Authorization Bearer token"))?;

    verify_access_token(token).map_err(AppError::unauthorized)
}

pub fn require_admin_claims(headers: &HeaderMap) -> Result<JwtClaims, AppError> {
    let claims = extract_bearer_claims(headers)?;
    if !claims.roles.iter().any(|r| r == "ADMIN") {
        return Err(AppError::forbidden("Admin role is required"));
    }
    Ok(claims)
}
