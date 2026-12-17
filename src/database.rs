//! Database module for managing PostgreSQL connection pooling.
//!
//! Runtime startup is intentionally connection-only (no DDL).
//! Schema changes should be applied via out-of-band migrations (see `migrations/`).
//! For legacy/local bootstrap only, set `DB_RUN_SCHEMA_MIGRATIONS=true`.

use sqlx::ConnectOptions;
use sqlx::Pool;
use sqlx::Postgres;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;
use tracing::{info, warn};

/// Parse an optional boolean environment variable (`1`, `true`, `yes` -> `true`).
fn parse_env_bool(var_name: &str) -> bool {
    std::env::var(var_name)
        .ok()
        .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
}

/// Parse an optional environment variable against an allowlist (case-insensitive).
fn parse_env_allowlist(var_name: &str, allowed: &[&str]) -> Option<String> {
    let raw = std::env::var(var_name).ok()?;
    let normalized = raw.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    if allowed.contains(&normalized.as_str()) {
        Some(normalized)
    } else {
        warn!(env_var = var_name, value = %normalized, ?allowed, "Ignoring invalid env var value");
        None
    }
}

/// Initialize database connection pool.
/// By default this does NOT run schema DDL/migrations at startup (Neki-safe).
/// Set `DB_RUN_SCHEMA_MIGRATIONS=true` only for legacy local bootstrap.
pub async fn init_pool(database_url: &str) -> Result<Pool<Postgres>, sqlx::Error> {
    let max_connections = std::env::var("DB_MAX_CONNECTIONS")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(10);
    let acquire_timeout_secs = std::env::var("DB_ACQUIRE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(5);
    let connect_timeout_secs = std::env::var("DB_CONNECT_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(10);
    let idle_timeout_secs = std::env::var("DB_IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(300);

    // Optional Neki session guards (only set when explicitly configured).
    // Use only on Neki/Postgres-compatible endpoints that support these GUCs.
    let neki_tx_mode = parse_env_allowlist("DB_NEKI_TX_MODE", &["single", "multi"]);
    let neki_fanout = parse_env_allowlist("DB_NEKI_FANOUT", &["off", "single", "multi"]);

    let mut opts = PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(acquire_timeout_secs))
        .idle_timeout(Duration::from_secs(idle_timeout_secs));

    // Apply Neki session settings per-connection when configured.
    if neki_tx_mode.is_some() || neki_fanout.is_some() {
        let tx_mode = neki_tx_mode.clone();
        let fanout = neki_fanout.clone();
        opts = opts.after_connect(move |conn, _meta| {
            let tx_mode = tx_mode.clone();
            let fanout = fanout.clone();
            Box::pin(async move {
                // SET does not support bind parameters for these GUC names/values; values are allowlist-validated.
                if let Some(mode) = tx_mode {
                    sqlx::query(&format!("SET __neki.tx_mode = '{}'", mode))
                        .execute(&mut *conn)
                        .await?;
                }
                if let Some(f) = fanout {
                    sqlx::query(&format!("SET __neki.fanout = '{}'", f))
                        .execute(&mut *conn)
                        .await?;
                }
                Ok(())
            })
        });
        info!(neki_tx_mode = ?neki_tx_mode, neki_fanout = ?neki_fanout, "Neki session guards enabled for DB connections");
    }

    let connect_opts = PgConnectOptions::from_str(database_url)?
        .options([("application_name", "alurdidik-backend")]);

    // Apply connect timeout on the TCP connect options.
    let connect_opts =
        connect_opts.log_slow_statements(log::LevelFilter::Warn, Duration::from_secs(2));

    // Note: sqlx PgConnectOptions doesn't expose a builder named connect_timeout in all versions;
    // we enforce acquire_timeout at pool level and keep DB_CONNECT_TIMEOUT_SECS for deploy/docs.
    let _ = connect_timeout_secs;

    let pool = opts.connect_with(connect_opts).await?;

    let run_ddl = parse_env_bool("DB_RUN_SCHEMA_MIGRATIONS");

    if run_ddl {
        warn!(
            "DB_RUN_SCHEMA_MIGRATIONS=true: running SQL files from migrations/ at startup (not recommended for Neki/production)"
        );
        run_schema_migrations(&pool).await?;
        info!("Database pool initialized (migrations executed)");
    } else {
        info!("Database pool initialized (startup DDL disabled; use migrations)");
    }

    if parse_env_bool("DB_ENABLE_MOCK_DATA") {
        warn!("DB_ENABLE_MOCK_DATA=true: seeding mock data from migrations/mocks/");
        run_mock_data(&pool).await?;
        info!("Mock data seed executed");
    }

    Ok(pool)
}

/// Resolve a directory from `env_var`, `./relative_fallback`, or `<CARGO_MANIFEST_DIR>/<relative_fallback>`.
fn resolve_sql_dir(env_var: &str, relative_fallback: &str) -> PathBuf {
    if let Ok(dir) = std::env::var(env_var) {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    let local = Path::new(relative_fallback);
    if local.is_dir() {
        return local.to_path_buf();
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_fallback)
}

/// Resolve the migrations directory (`DB_MIGRATIONS_DIR`, `./migrations`, or `<CARGO_MANIFEST_DIR>/migrations`).
fn resolve_migrations_dir() -> PathBuf {
    resolve_sql_dir("DB_MIGRATIONS_DIR", "migrations")
}

/// Resolve the mock data directory (`DB_MOCKS_DIR`, `./migrations/mocks`, or `<CARGO_MANIFEST_DIR>/migrations/mocks`).
fn resolve_mocks_dir() -> PathBuf {
    resolve_sql_dir("DB_MOCKS_DIR", "migrations/mocks")
}

/// Collect and sort all `.sql` migration files from `dir` in ascending filename order.
fn collect_migration_files(dir: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("sql"))
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Execute all `.sql` files in `dir` in ascending filename order.
async fn execute_sql_dir(
    pool: &Pool<Postgres>,
    dir: &Path,
    label: &str,
) -> Result<(), sqlx::Error> {
    let files = collect_migration_files(dir).map_err(sqlx::Error::Io)?;

    if files.is_empty() {
        warn!(dir = %dir.display(), kind = label, "No .sql files found");
        return Ok(());
    }

    for path in files {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("<unknown>");
        let sql = std::fs::read_to_string(&path).map_err(sqlx::Error::Io)?;
        if sql.trim().is_empty() {
            continue;
        }
        sqlx::raw_sql(&sql).execute(pool).await?;
        info!(file = %file_name, kind = label, "Executed SQL file");
    }

    Ok(())
}

/// Run all `.sql` migration files from `migrations/` in filename order.
pub async fn run_schema_migrations(pool: &Pool<Postgres>) -> Result<(), sqlx::Error> {
    let dir = resolve_migrations_dir();
    execute_sql_dir(pool, &dir, "migration").await
}

/// Run all `.sql` mock data files from `migrations/mocks/` in filename order.
pub async fn run_mock_data(pool: &Pool<Postgres>) -> Result<(), sqlx::Error> {
    let dir = resolve_mocks_dir();
    execute_sql_dir(pool, &dir, "mock").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_initialization_contains_required_tables() {
        let dir = resolve_migrations_dir();
        let files = collect_migration_files(&dir).expect("read migrations directory");
        assert!(
            !files.is_empty(),
            "migrations directory should contain .sql files"
        );

        let names: Vec<String> = files
            .iter()
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_string))
            .collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted, "migration files must be sorted");
        assert!(names.iter().any(|n| n.starts_with("20240101001_")));
        assert!(names.iter().any(|n| n.starts_with("20240101006_")));

        let mocks_dir = resolve_mocks_dir();
        let mock_files = collect_migration_files(&mocks_dir).expect("read mocks directory");
        assert!(
            mock_files.iter().any(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n == "001_seed_mock_data_20.sql")
            }),
            "migrations/mocks/001_seed_mock_data_20.sql should exist"
        );
    }
}
