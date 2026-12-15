/// Logging configuration for the AlurDidik Backend API.
/// Organizes log files as `<LOG_DIR>/<APP_NAME>/YYYY/MM/YYYY-MM-DD.log`
/// (e.g. `logs/alurdidik/2026/12/2026-12-15.log`) and supports customization via:
/// - `LOG_DIR`: root directory for logs (default: `logs`)
/// - `APP_NAME`: application folder name (default: `alurdidik`)
/// - `LOG_PATH`: full `<root>/<app_name>` override (e.g. `/var/log/alurdidik` -> `/var/log/alurdidik/YYYY/MM/YYYY-MM-DD.log`)
/// - `RUST_LOG`: log level filter (default: `info,backend=debug,sqlx=warn`)

use axum::{extract::Request, middleware::Next, response::Response};
use sqlx::types::chrono::{Local, NaiveDate};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::PathBuf,
    time::Instant,
};
use tracing::{info, warn};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogTarget {
    pub root_dir: PathBuf,
}

/// Resolve the `<LOG_DIR>/<APP_NAME>` root directory from `LOG_PATH`, or `LOG_DIR` + `APP_NAME`.
pub fn resolve_log_target(
    log_path: Option<&str>,
    log_dir: Option<&str>,
    app_name: Option<&str>,
) -> LogTarget {
    if let Some(raw_path) = log_path.map(str::trim).filter(|s| !s.is_empty()) {
        return LogTarget {
            root_dir: PathBuf::from(raw_path),
        };
    }

    let base_dir = log_dir
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("logs");
    let app = app_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("alurdidik");

    LogTarget {
        root_dir: PathBuf::from(base_dir).join(app),
    }
}

/// Build the date-partitioned path `<root_dir>/YYYY/MM/YYYY-MM-DD.log`.
pub fn dated_log_file_path(target: &LogTarget, date: NaiveDate) -> PathBuf {
    target
        .root_dir
        .join(date.format("%Y").to_string())
        .join(date.format("%m").to_string())
        .join(format!("{}.log", date.format("%Y-%m-%d")))
}

/// A `Write` implementation that automatically routes log writes into
/// `<root_dir>/YYYY/MM/YYYY-MM-DD.log` and rolls over at midnight.
struct DatePartitionedWriter {
    target: LogTarget,
    current_date: NaiveDate,
    file: File,
}

impl DatePartitionedWriter {
    fn new(target: LogTarget) -> io::Result<Self> {
        let today = Local::now().date_naive();
        let file = open_dated_log_file(&target, today)?;
        Ok(Self {
            target,
            current_date: today,
            file,
        })
    }

    fn rotate_if_needed(&mut self) -> io::Result<()> {
        let today = Local::now().date_naive();
        if today != self.current_date {
            self.file.flush()?;
            self.file = open_dated_log_file(&self.target, today)?;
            self.current_date = today;
        }
        Ok(())
    }
}

impl Write for DatePartitionedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.rotate_if_needed()?;
        self.file.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

fn open_dated_log_file(target: &LogTarget, date: NaiveDate) -> io::Result<File> {
    let full_path = dated_log_file_path(target, date);
    if let Some(parent) = full_path.parent() {
        fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(full_path)
}

/// Initialize dual-layer tracing (stdout + non-blocking date-partitioned file writer).
/// Keep the returned `WorkerGuard` alive for the lifetime of the application.
pub fn init_logging() -> WorkerGuard {
    let target = resolve_log_target(
        env::var("LOG_PATH").ok().as_deref(),
        env::var("LOG_DIR").ok().as_deref(),
        env::var("APP_NAME").ok().as_deref(),
    );

    let today = Local::now().date_naive();
    let initial_path = dated_log_file_path(&target, today);

    let writer = DatePartitionedWriter::new(target.clone())
        .expect("Failed to initialize date-partitioned log file");
    let (non_blocking_file, guard) = tracing_appender::non_blocking(writer);

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,backend=debug,sqlx=warn"));

    let stdout_layer = tracing_subscriber::fmt::layer()
        .with_target(true)
        .with_thread_ids(false);

    let file_layer = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_target(true)
        .with_writer(non_blocking_file);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(stdout_layer)
        .with(file_layer)
        .init();

    info!(
        log_path = %initial_path.display(),
        "Logging initialized (partitioned by app/YYYY/MM/YYYY-MM-DD.log)"
    );

    guard
}

/// Axum middleware that logs HTTP method, path, status code, and latency.
pub async fn http_logging_middleware(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().path().to_string();
    let start = Instant::now();

    let response = next.run(req).await;
    let status = response.status();
    let latency_ms = start.elapsed().as_millis();

    if status.is_server_error() {
        warn!(%method, path = %uri, status = status.as_u16(), latency_ms, "HTTP request completed with server error");
    } else {
        info!(%method, path = %uri, status = status.as_u16(), latency_ms, "HTTP request completed");
    }

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_log_target_defaults() {
        let target = resolve_log_target(None, None, None);
        assert_eq!(target.root_dir, PathBuf::from("logs/alurdidik"));
    }

    #[test]
    fn test_resolve_log_target_custom_dir_and_app_name() {
        let target = resolve_log_target(None, Some("/tmp/logs"), Some("alurdidik-api"));
        assert_eq!(target.root_dir, PathBuf::from("/tmp/logs/alurdidik-api"));
    }

    #[test]
    fn test_resolve_log_target_full_log_path_overrides() {
        let target = resolve_log_target(
            Some("/var/log/alurdidik"),
            Some("/ignored"),
            Some("ignored"),
        );
        assert_eq!(target.root_dir, PathBuf::from("/var/log/alurdidik"));
    }

    #[test]
    fn test_dated_log_file_path_app_year_month_date() {
        let target = resolve_log_target(None, Some("logs"), Some("alurdidik"));
        let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        assert_eq!(
            dated_log_file_path(&target, date),
            PathBuf::from("logs/alurdidik/2026/12/2026-12-15.log")
        );
    }
}
