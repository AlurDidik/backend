mod academic;
mod academic_ops;
mod auth;
mod auth_ops;
mod database;
/// Main entry point for the AlurDidik Backend API.
///
/// Initializes the database connection pool with multi-schema architecture:
/// - `auth_schema`: Identity & Access Management (IAM), sessions, password history, audit logs
/// - `academic_schema`: PPDB, students, teachers, grades, reports, and academic operations
mod errors;
mod i18n;
mod logging;
mod routes;

rust_i18n::i18n!("locales", fallback = "en");

use axum::Router;
use axum::error_handling::HandleErrorLayer;
use axum::http::HeaderValue;
use axum::middleware::from_fn;
use dotenv::dotenv;
use sqlx::{Pool, Postgres};
use std::env;
use std::time::Duration;
use tower::buffer::BufferLayer;
use tower::limit::RateLimitLayer;
use tower::load_shed::LoadShedLayer;
use tower::{BoxError, ServiceBuilder};

use crate::errors::AppError;

/// Re-export services for use by API routes
pub use academic::{
    create_admission, enroll_student, get_student, get_term_report, publish_term_report,
};
pub use auth::{
    assign_role, change_password, confirm_password_reset, get_user_permissions, get_user_roles,
    is_password_in_history, login, logout_user, record_audit_log, refresh_session, register_user,
    request_password_reset, verify_account,
};

/// Build the application router with separated Auth & Academic API routes and Swagger UIs.
///
/// Layers (outermost -> innermost on request):
/// 1. Request ID tracking
/// 2. HTTP logging
/// 3. Request timing
/// 4. Tower rate limiting (RateLimitLayer + LoadShed + Buffer) -> maps to AppError::RateLimit (429)
/// 5. Route definitions
pub fn create_app(pool: Pool<Postgres>) -> Router {
    let router = Router::new()
        .nest("/api/v1/auth", routes::auth::auth_router(pool.clone()))
        .nest("/api/v1/academic", routes::academic::academic_router(pool))
        .merge(routes::auth::auth_swagger())
        .merge(routes::academic::academic_swagger());

    // Global rate limit using Tower's RateLimit middleware.
    // RateLimitLayer pends when exhausted; LoadShed turns that into an Overloaded error,
    // and HandleErrorLayer maps it to AppError::RateLimit (HTTP 429).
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
        // Shed when saturated (returns Overloaded -> mapped to AppError::RateLimit/429).
        .layer(LoadShedLayer::new())
        // Small buffer: allows one in-flight wait slot; extra requests get shed (429)
        // instead of being queued indefinitely.
        .layer(BufferLayer::new(1))
        // Tower rate-limit middleware (required): paces requests to max_requests per window.
        .layer(RateLimitLayer::new(
            max_requests,
            Duration::from_secs(refill_secs),
        ));

    // Last `.layer()` is outermost on request.
    // Flow: cors -> request_id -> locale -> logging -> timing -> rate_limit -> handler
    router
        .layer(rate_limit_layer) // Tower rate limiting (429 via AppError::RateLimit)
        .layer(from_fn(timing_middleware)) // Request latency tracking
        .layer(from_fn(logging::http_logging_middleware)) // HTTP request logging
        .layer(from_fn(locale_middleware)) // Bind locale for rust_i18n
        .layer(from_fn(request_id_middleware)) // Request ID correlation
        .layer(from_fn(cors_middleware)) // CORS headers & OPTIONS preflight (outermost)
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

/// Bind request locale (from Accept-Language) for localized responses.
async fn locale_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let locale = crate::i18n::resolve_locale(req.headers());
    let trace_id = req
        .headers()
        .get("X-Request-ID")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    crate::i18n::scope_request_context(locale, trace_id, next.run(req)).await
}

// Generate a unique request ID for distributed tracing
async fn request_id_middleware(
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    // Try to get existing request ID from header, otherwise generate new one
    let request_id = req
        .headers()
        .get("X-Request-ID")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    // Propagate to request so downstream middleware/handlers/errors can use it.
    if let Ok(value) = HeaderValue::from_str(&request_id) {
        req.headers_mut().insert("X-Request-ID", value.clone());
        let mut response = next.run(req).await;
        response.headers_mut().insert("X-Request-ID", value);
        return response;
    }

    next.run(req).await
}

/// Track request latency and log it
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

    // Log timing for slow requests (> 1s) and all errors
    if latency_ms > 1000 || !status.is_success() {
        tracing::info!(
            %method,
            %path,
            %latency_ms,
            %status,
            "Request completed"
        );
    }

    response
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenv().ok();

    // Initialize dual-output logging (stdout + customizable file path via LOG_PATH / LOG_DIR)
    let _log_guard = logging::init_logging();

    // Retrieve database URL from environment variables
    // Expected format: postgresql://user:password@host:port/database
    let database_url = match env::var("DATABASE_URL") {
        Ok(url) if !url.trim().is_empty() => url,
        _ => {
            tracing::error!("DATABASE_URL must be set in .env file or environment");
            return Err("DATABASE_URL must be set in .env file or environment".into());
        }
    };

    // Initialize database connection pool and run schema migrations (idempotent)
    let pool = match database::init_pool(&database_url).await {
        Ok(pool) => pool,
        Err(err) => {
            tracing::error!(error = %err, "Failed to initialize database pool");
            return Err(err.into());
        }
    };

    let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("{}:{}", host, port);

    println!("🚀 AlurDidik Backend API Starting on http://{}", addr);
    println!("📊 Database connected with multi-schema architecture");
    println!("   - auth_schema: IAM, sessions, password history & audit");
    println!("   - academic_schema: PPDB, students, teachers, grades & reports");
    println!("📖 Swagger UI (Auth):     http://{}/api/v1/auth/docs", addr);
    println!(
        "📖 Swagger UI (Academic): http://{}/api/v1/academic/docs",
        addr
    );

    let app = create_app(pool);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use utoipa::OpenApi;

    #[tokio::test]
    #[ignore = "requires a running PostgreSQL instance and DATABASE_URL"]
    async fn test_database_pool_creation() {
        let test_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let pool = sqlx::PgPool::connect(&test_url)
            .await
            .expect("Failed to connect to test database");
        assert!(!pool.is_closed());
    }

    #[test]
    fn test_separated_openapi_specs() {
        let auth_spec = routes::auth::AuthApiDoc::openapi();
        let academic_spec = routes::academic::AcademicApiDoc::openapi();

        assert!(auth_spec.paths.paths.contains_key("/api/v1/auth/login"));
        assert!(
            !auth_spec
                .paths
                .paths
                .contains_key("/api/v1/academic/admissions")
        );

        assert!(
            academic_spec
                .paths
                .paths
                .contains_key("/api/v1/academic/admissions")
        );
        assert!(!academic_spec.paths.paths.contains_key("/api/v1/auth/login"));
    }
}
