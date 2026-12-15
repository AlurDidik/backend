/// Main entry point for the AlurDidik Backend API.
///
/// Initializes the database connection pool with multi-schema architecture:
/// - `auth_schema`: Identity & Access Management (IAM), sessions, password history, audit logs
/// - `academic_schema`: PPDB, students, teachers, grades, reports, and academic operations

mod academic;
mod auth;
mod database;
mod logging;
mod routes;

use axum::{middleware, Router};
use dotenv::dotenv;
use sqlx::{Pool, Postgres};
use std::env;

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
pub fn create_app(pool: Pool<Postgres>) -> Router {
    Router::new()
        .nest("/api/v1/auth", routes::auth::auth_router(pool.clone()))
        .nest("/api/v1/academic", routes::academic::academic_router(pool))
        .merge(routes::auth::auth_swagger())
        .merge(routes::academic::academic_swagger())
        .layer(middleware::from_fn(logging::http_logging_middleware))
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
    println!("📖 Swagger UI (Academic): http://{}/api/v1/academic/docs", addr);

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
        assert!(!auth_spec.paths.paths.contains_key("/api/v1/academic/admissions"));

        assert!(academic_spec.paths.paths.contains_key("/api/v1/academic/admissions"));
        assert!(!academic_spec.paths.paths.contains_key("/api/v1/auth/login"));
    }
}
