use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use sqlx::{Pool, Postgres};

use crate::error::AppError;
use crate::utils::jwt::JwtClaims;

#[derive(Debug, Clone)]
struct CachedSession {
    user_id: i64,
    cached_at: Instant,
}

/// Short-TTL in-memory cache for active session checks, invalidated immediately on logout/revoke.
pub struct SessionCache {
    ttl: Duration,
    entries: Mutex<HashMap<String, CachedSession>>,
}

impl SessionCache {
    pub fn new(ttl_secs: u64) -> Self {
        Self {
            ttl: Duration::from_secs(ttl_secs),
            entries: Mutex::new(HashMap::new()),
        }
    }

    pub fn is_cached_valid(&self, session_id: &str, user_id: i64) -> bool {
        if self.ttl.is_zero() {
            return false;
        }
        let now = Instant::now();
        let mut guard = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match guard.get(session_id) {
            Some(entry)
                if entry.user_id == user_id && now.duration_since(entry.cached_at) < self.ttl =>
            {
                true
            }
            Some(_) => {
                guard.remove(session_id);
                false
            }
            None => false,
        }
    }

    pub fn mark_valid(&self, session_id: &str, user_id: i64) {
        if self.ttl.is_zero() {
            return;
        }
        let now = Instant::now();
        let mut guard = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.len() > 2048 {
            guard.retain(|_, v| now.duration_since(v.cached_at) < self.ttl);
        }
        guard.insert(
            session_id.to_string(),
            CachedSession {
                user_id,
                cached_at: now,
            },
        );
    }

    pub fn invalidate_session(&self, session_id: &str) {
        let mut guard = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.remove(session_id);
    }

    pub fn invalidate_user(&self, user_id: i64) {
        let mut guard = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.retain(|_, v| v.user_id != user_id);
    }
}

static G_SESSION_CACHE: OnceLock<SessionCache> = OnceLock::new();

/// Global shared session cache (`AUTH_SESSION_CACHE_TTL_SECS`, default `5`s; `0` disables cache).
pub fn session_cache() -> &'static SessionCache {
    G_SESSION_CACHE.get_or_init(|| {
        let ttl = std::env::var("AUTH_SESSION_CACHE_TTL_SECS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(5);
        SessionCache::new(ttl)
    })
}

/// Require `ADMIN` role on JWT claims.
pub fn require_admin(claims: &JwtClaims) -> Result<(), AppError> {
    if claims.roles.iter().any(|r| r == "ADMIN") {
        Ok(())
    } else {
        Err(AppError::forbidden("Admin role is required"))
    }
}

/// Require `ADMIN` role or at least one matching permission code from `auth_schema.permissions`.
pub async fn require_any_permission(
    pool: &Pool<Postgres>,
    claims: &JwtClaims,
    required: &[&str],
) -> Result<(), AppError> {
    if claims.roles.iter().any(|r| r == "ADMIN") {
        return Ok(());
    }
    if required
        .iter()
        .any(|req| claims.permissions.iter().any(|p| p == req))
    {
        return Ok(());
    }
    if claims.permissions.is_empty() {
        let perms = crate::services::auth_service::get_user_permissions(pool, claims.sub).await?;
        if required.iter().any(|req| perms.iter().any(|p| p == req)) {
            return Ok(());
        }
    }
    Err(AppError::forbidden(format!(
        "Missing required permission (one of: {})",
        required.join(", ")
    )))
}

/// Require `ADMIN` role or a specific permission code.
pub async fn require_permission(
    pool: &Pool<Postgres>,
    claims: &JwtClaims,
    permission: &str,
) -> Result<(), AppError> {
    require_any_permission(pool, claims, &[permission]).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_cache_marks_and_invalidates_sessions() {
        let cache = SessionCache::new(30);
        assert!(!cache.is_cached_valid("sid-1", 10));

        cache.mark_valid("sid-1", 10);
        cache.mark_valid("sid-2", 10);
        cache.mark_valid("sid-3", 20);
        assert!(cache.is_cached_valid("sid-1", 10));
        assert!(!cache.is_cached_valid("sid-1", 99));

        cache.invalidate_session("sid-1");
        assert!(!cache.is_cached_valid("sid-1", 10));
        assert!(cache.is_cached_valid("sid-2", 10));

        cache.invalidate_user(10);
        assert!(!cache.is_cached_valid("sid-2", 10));
        assert!(cache.is_cached_valid("sid-3", 20));
    }
}
