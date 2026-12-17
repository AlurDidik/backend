use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error::AppError;

#[derive(Debug, Clone)]
struct WindowEntry {
    count: u64,
    window_started_at: Instant,
}

#[derive(Debug, Clone, Copy)]
pub struct RateLimitInfo {
    pub limit: u64,
    pub remaining: u64,
    pub reset_secs: u64,
}

/// Thread-safe per-client fixed-window rate limiter.
#[derive(Clone)]
pub struct IpRateLimiter {
    max_requests: u64,
    window: Duration,
    entries: Arc<Mutex<HashMap<String, WindowEntry>>>,
}

impl IpRateLimiter {
    /// Create a new rate limiter allowing `max_requests` per `window_secs`.
    pub fn new(max_requests: u64, window_secs: u64) -> Self {
        Self {
            max_requests: max_requests.max(1),
            window: Duration::from_secs(window_secs.max(1)),
            entries: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Increment the counter for `key` and return quota info or remaining wait seconds.
    pub fn check_and_increment(&self, key: &str) -> Result<RateLimitInfo, u64> {
        let now = Instant::now();
        let mut guard = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        // Opportunistic cleanup to avoid unbounded growth under many distinct IPs.
        if guard.len() > 1024 {
            guard.retain(|_, entry| now.duration_since(entry.window_started_at) < self.window);
        }

        let entry = guard.entry(key.to_string()).or_insert(WindowEntry {
            count: 0,
            window_started_at: now,
        });

        let elapsed = now.duration_since(entry.window_started_at);
        if elapsed >= self.window {
            entry.count = 0;
            entry.window_started_at = now;
        }

        let reset_secs = self
            .window
            .saturating_sub(now.duration_since(entry.window_started_at))
            .as_secs()
            .max(1);

        if entry.count >= self.max_requests {
            return Err(reset_secs);
        }

        entry.count += 1;
        let remaining = self.max_requests.saturating_sub(entry.count);

        Ok(RateLimitInfo {
            limit: self.max_requests,
            remaining,
            reset_secs,
        })
    }
}

fn extract_client_key(headers: &HeaderMap) -> String {
    if let Some(forwarded) = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        return forwarded.to_string();
    }

    if let Some(real_ip) = headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        return real_ip.to_string();
    }

    "anonymous".to_string()
}

/// Axum middleware enforcing per-IP rate limiting with `Retry-After` and `X-RateLimit-*` headers.
pub async fn ip_rate_limit_middleware(
    State(limiter): State<IpRateLimiter>,
    req: Request,
    next: Next,
) -> Response {
    let client_key = extract_client_key(req.headers());
    match limiter.check_and_increment(&client_key) {
        Ok(info) => {
            let mut response = next.run(req).await;
            let headers = response.headers_mut();
            if let Ok(val) = HeaderValue::from_str(&info.limit.to_string()) {
                headers.insert("X-RateLimit-Limit", val);
            }
            if let Ok(val) = HeaderValue::from_str(&info.remaining.to_string()) {
                headers.insert("X-RateLimit-Remaining", val);
            }
            if let Ok(val) = HeaderValue::from_str(&info.reset_secs.to_string()) {
                headers.insert("X-RateLimit-Reset", val);
            }
            response
        }
        Err(retry_after_secs) => {
            tracing::warn!(
                client = %client_key,
                retry_after_secs,
                "Public PPDB rate limit exceeded"
            );
            AppError::rate_limit_with_retry(retry_after_secs).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limiter_blocks_after_max_requests_and_isolates_clients() {
        let limiter = IpRateLimiter::new(2, 60);

        let first = limiter
            .check_and_increment("10.0.0.1")
            .expect("1st allowed");
        assert_eq!(first.remaining, 1);

        let second = limiter
            .check_and_increment("10.0.0.1")
            .expect("2nd allowed");
        assert_eq!(second.remaining, 0);

        let third = limiter.check_and_increment("10.0.0.1");
        assert!(matches!(third, Err(secs) if (1..=60).contains(&secs)));

        // Another client IP still has its own independent quota.
        let other = limiter
            .check_and_increment("10.0.0.2")
            .expect("other IP allowed");
        assert_eq!(other.remaining, 1);
    }
}
