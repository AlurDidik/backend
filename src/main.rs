use dotenv::dotenv;

use backend::{config::AppConfig, create_app, database, logging};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let _log_guard = logging::init_logging();

    let config = AppConfig::from_env().map_err(|e| format!("Config error: {e}"))?;
    let pool = database::init_pool(&config.database_url).await?;

    let app = create_app(pool);
    let bind_addr = config.bind_addr();

    tracing::info!(%bind_addr, "Starting AlurDidik API server (auth + academic)");
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
