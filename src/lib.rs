#![warn(clippy::all)]

pub mod config;
pub mod database;
pub mod dtos;
pub mod error;
pub mod handlers;
pub mod i18n;
pub mod logging;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod state;
pub mod utils;

// Backward-compatible aliases (existing internal paths)
pub use error as errors;
pub use repositories::academic_repository as academic_ops;
pub use repositories::auth_repository as auth_ops;
pub use services::academic_service as academic;
pub use services::auth_service as auth;

rust_i18n::i18n!("locales", fallback = "en");

use std::env;
use std::time::Duration;

use axum::Router;
use axum::error_handling::HandleErrorLayer;
use axum::http::HeaderValue;
use axum::middleware::from_fn;
use sqlx::{Pool, Postgres};
use tower::buffer::BufferLayer;
use tower::limit::RateLimitLayer;
use tower::load_shed::LoadShedLayer;
use tower::{BoxError, ServiceBuilder};
use utoipa::OpenApi;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa_swagger_ui::SwaggerUi;

use crate::error::AppError;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "AlurDidik API",
        version = "1.0.0",
        description = "Unified API documentation for AlurDidik (Auth, Academic, and PPDB Public)."
    ),
    tags(
        (name = "Auth - Registration & Verification", description = "User registration, email/phone verification, and resend verification"),
        (name = "Auth - Session", description = "Login, refresh token, and logout"),
        (name = "Auth - Password", description = "Change password and password reset flow"),
        (name = "Auth - Profile & Sessions", description = "Current user profile and active session management"),
        (name = "Auth - Menus", description = "Menu tree, menu CRUD, and role-menu assignment"),
        (name = "Auth - RBAC & Admin", description = "Users, roles, permissions, assignments, and audit logs"),
        (name = "Academic - Admissions (PPDB)", description = "Admission periods, quotas, applications, decisions, and documents"),
        (name = "Academic - Transfers", description = "Student transfer requests, decisions, and grade conversions"),
        (name = "Academic - Teacher Recruitment", description = "Teacher vacancies, applications, and hiring decisions"),
        (name = "Academic - Master Data", description = "Academic years/terms, grade levels, subjects, classes, teachers, and assignments"),
        (name = "Academic - Grading & Reports", description = "Grades, summaries, term reports, enrollment, and student report publishing"),
        (name = "PPDB Public - Reference", description = "Public reference data for PPDB (years, grade levels, periods, quotas)"),
        (name = "PPDB Public - Registration", description = "Public PPDB registration, document upload, and status check")
    )
)]
struct ApiDoc;

pub fn merged_openapi() -> utoipa::openapi::OpenApi {
    let mut doc = ApiDoc::openapi();
    doc.merge(routes::auth::AuthApiDoc::openapi());
    doc.merge(routes::academic::AcademicApiDoc::openapi());
    doc.merge(routes::ppdb_public::PpdbPublicApiDoc::openapi());

    // Add bearer auth scheme so Swagger UI shows "Authorize" and can send JWT.
    let components = doc.components.get_or_insert_with(Default::default);
    components.add_security_scheme(
        "bearer_auth",
        SecurityScheme::Http(
            HttpBuilder::new()
                .scheme(HttpAuthScheme::Bearer)
                .bearer_format("JWT")
                .description(Some(
                    "Paste JWT access token from /api/v1/auth/login (without 'Bearer ' prefix).",
                ))
                .build(),
        ),
    );

    // Apply bearer auth by default; public endpoints explicitly opt out.
    let bearer_req = utoipa::openapi::security::SecurityRequirement::new(
        "bearer_auth",
        std::iter::empty::<String>(),
    );
    for (path, item) in doc.paths.paths.iter_mut() {
        let is_public = path.starts_with("/api/v1/public/ppdb")
            || matches!(
                path.as_str(),
                "/api/v1/auth/register"
                    | "/api/v1/auth/verify"
                    | "/api/v1/auth/verify/resend"
                    | "/api/v1/auth/login"
                    | "/api/v1/auth/refresh"
                    | "/api/v1/auth/password-reset/request"
                    | "/api/v1/auth/password-reset/confirm"
            );
        let ops = [
            &mut item.get,
            &mut item.post,
            &mut item.put,
            &mut item.patch,
            &mut item.delete,
        ];
        for op in ops {
            if let Some(op) = op {
                if is_public {
                    op.security = Some(Vec::new()); // no auth
                } else {
                    op.security = Some(vec![bearer_req.clone()]);
                }
            }
        }
    }

    doc
}

pub fn swagger_ui() -> SwaggerUi {
    SwaggerUi::new("/docs").url("/api-docs/openapi.json", merged_openapi())
}

/// Build the application router with separated Auth & Academic API routes and a unified Swagger UI.
pub fn create_app(pool: Pool<Postgres>) -> Router {
    let router = Router::new()
        .nest("/api/v1/auth", routes::auth::auth_router(pool.clone()))
        .nest(
            "/api/v1/academic",
            routes::academic::academic_router(pool.clone()),
        )
        .nest(
            "/api/v1/public/ppdb",
            routes::ppdb_public::ppdb_public_router(pool),
        )
        .merge(swagger_ui());

    let max_requests = env::var("RATE_LIMIT_MAX_REQUESTS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(20);
    let refill_secs = env::var("RATE_LIMIT_REFILL_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(60);
    tracing::info!(
        max_requests,
        refill_secs,
        "Rate limiting enabled (tower::limit::RateLimitLayer -> AppError::RateLimit/429)"
    );

    let rate_limit_layer = ServiceBuilder::new()
        .layer(HandleErrorLayer::new(|err: BoxError| async move {
            if err.is::<tower::load_shed::error::Overloaded>() {
                tracing::warn!(error = %err, "Request rejected by rate limiter");
                AppError::rate_limit()
            } else {
                tracing::error!(error = %err, "Unhandled service middleware error");
                AppError::internal("error.service_unavailable")
            }
        }))
        .layer(LoadShedLayer::new())
        .layer(BufferLayer::new(1))
        .layer(RateLimitLayer::new(
            max_requests,
            Duration::from_secs(refill_secs),
        ));

    router
        .layer(rate_limit_layer)
        .layer(from_fn(timing_middleware))
        .layer(from_fn(logging::http_logging_middleware))
        .layer(from_fn(locale_middleware))
        .layer(from_fn(request_id_middleware))
        .layer(from_fn(cors_middleware))
}

async fn cors_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::http::{Method, StatusCode, header};
    use axum::response::IntoResponse;

    let allowed = env::var("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000,http://127.0.0.1:3000".to_string());
    let req_origin = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    let matched_origin = if allowed.trim() == "*" {
        Some("*".to_string())
    } else if let Some(origin) = &req_origin {
        allowed
            .split(',')
            .map(str::trim)
            .find(|o| *o == origin)
            .map(str::to_string)
    } else {
        None
    };

    let mut response = if req.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };

    if let Some(origin) = matched_origin {
        let headers = response.headers_mut();
        if let Ok(val) = HeaderValue::from_str(&origin) {
            headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, val);
        }
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST, PUT, PATCH, DELETE, OPTIONS"),
        );
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("Content-Type, Authorization, Accept-Language, X-Request-ID"),
        );
        if origin != "*" {
            headers.insert(
                header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                HeaderValue::from_static("true"),
            );
        }
        headers.insert(header::VARY, HeaderValue::from_static("Origin"));
    }

    response
}

async fn locale_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let locale = i18n::resolve_locale(req.headers());
    let trace_id = req
        .headers()
        .get("X-Request-ID")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    i18n::scope_request_context(locale, trace_id, next.run(req)).await
}

async fn request_id_middleware(
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let request_id = req
        .headers()
        .get("X-Request-ID")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    if let Ok(value) = HeaderValue::from_str(&request_id) {
        req.headers_mut().insert("X-Request-ID", value.clone());
        let mut response = next.run(req).await;
        response.headers_mut().insert("X-Request-ID", value);
        return response;
    }

    next.run(req).await
}

async fn timing_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let start = std::time::Instant::now();
    let path = req.uri().path().to_string();
    let method = req.method().clone();

    let response = next.run(req).await;
    let latency_ms = start.elapsed().as_millis();
    let status = response.status();

    if latency_ms > 1000 || !status.is_success() {
        tracing::info!(
            %method,
            path = %path,
            status = status.as_u16(),
            latency_ms = latency_ms,
            "Request completed"
        );
    }

    response
}
