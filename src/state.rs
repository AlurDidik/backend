use axum::extract::FromRef;
use sqlx::{Pool, Postgres};

use crate::config::AppConfig;

#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: Pool<Postgres>,
    pub config: AppConfig,
}

impl AppState {
    pub fn new(pool: Pool<Postgres>, config: AppConfig) -> Self {
        Self { pool, config }
    }
}

impl FromRef<AppState> for Pool<Postgres> {
    fn from_ref(state: &AppState) -> Self {
        state.pool.clone()
    }
}

impl FromRef<AppState> for AppConfig {
    fn from_ref(state: &AppState) -> Self {
        state.config.clone()
    }
}
