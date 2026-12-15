/// Main entry point for the AlurDidik Backend API.
/// 
/// Initializes the database connection pool with multi-schema architecture:
/// - `auth_schema`: Identity & Access Management (IAM), sessions, password history, audit logs
/// - `academic_schema`: PPDB, students, teachers, grades, reports, and academic operations

mod database;
mod auth;
mod academic;

use dotenv::dotenv;
use std::env;
use tracing_subscriber;

/// Re-export services for use by API routes
pub use auth::{login, refresh_session, logout_user, change_password, is_password_in_history};
pub use academic::{
    create_admission, enroll_student, get_student, publish_term_report, get_term_report,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenv().ok();

    // Initialize tracing subscriber for structured logging
    tracing_subscriber::fmt::init();

    // Retrieve database URL from environment variables
    // Expected format: postgresql://user:password@host:port/database
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file or environment");

    // Initialize database connection pool and run schema migrations (idempotent)
    let _pool = database::init_pool(&database_url).await
        .expect("Failed to initialize database pool");

    println!("🚀 AlurDidik Backend API Starting...");
    println!("📊 Database connected with multi-schema architecture");
    println!("   - auth_schema: IAM, sessions, password history & audit");
    println!("   - academic_schema: PPDB, students, teachers, grades & reports");
    println!();
    println!("🔌 Connection pool ready. Listening for requests...");
    
    // TODO: Add your HTTP server setup here (axum, actix-web, or rocket)
    // Example with axum:
    // let app = create_router(pool);
    // let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    // axum::serve(listener, app).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    #[ignore = "requires a running PostgreSQL instance and DATABASE_URL"]
    async fn test_database_pool_creation() {
        // This test verifies the pool can be created
        let test_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let pool = sqlx::PgPool::connect(&test_url)
            .await
            .expect("Failed to connect to test database");
        assert!(!pool.is_closed());
    }
}