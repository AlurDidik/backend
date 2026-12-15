/// Authentication Service for auth_schema
/// Handles user registration, verification, authentication, RBAC, sessions,
/// password management/reset, and audit logging.

use bcrypt::{hash, verify};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::types::chrono::{DateTime, Utc};
use sqlx::{Pool, Postgres};
use std::time::Duration;
use utoipa::ToSchema;
use uuid::Uuid;

const MAX_FAILED_LOGIN_ATTEMPTS: i16 = 5;
const LOCKOUT_DURATION_MINUTES: i64 = 15;

/// Request body for user registration
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub username: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub password: String,
    pub full_name: String,
    pub role_code: Option<String>,
}

/// Response body for user registration
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterResponse {
    pub user_id: i64,
    pub username: String,
    pub is_verified: bool,
    pub verification_token: String,
    pub role_code: String,
}

/// Request body for login
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub identifier: String, // username or email
    pub password: String,
    pub ip_address: String,
}

/// Response body for successful login
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginResponse {
    pub user_id: i64,
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub role_codes: Vec<String>,
    pub session_token: String,
}

/// Response body for password reset request
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PasswordResetTokenResponse {
    pub reset_token: String,
    pub channel: String,
    pub expires_at: String,
}

/// Record an authentication/security event in auth_schema.auth_audit_logs
pub async fn record_audit_log(
    pool: &Pool<Postgres>,
    user_id: Option<i64>,
    event_type: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
    metadata: serde_json::Value,
) -> Result<(), String> {
    sqlx::query(
        "INSERT INTO auth_schema.auth_audit_logs (user_id, event_type, ip_address, user_agent, metadata)
         VALUES ($1, $2, $3::INET, $4, $5)",
    )
    .bind(user_id)
    .bind(event_type)
    .bind(ip_address)
    .bind(user_agent)
    .bind(metadata)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_record_audit_log", error = e.to_string()))?;

    Ok(())
}

/// Fetch active role codes for a user
pub async fn get_user_roles(pool: &Pool<Postgres>, user_id: i64) -> Result<Vec<String>, String> {
    let rows = sqlx::query_as::<_, CodeRow>(
        "SELECT r.code
         FROM auth_schema.user_roles ur
         JOIN auth_schema.roles r ON ur.role_id = r.id
         WHERE ur.user_id = $1
         ORDER BY r.code",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_fetch_user_roles", error = e.to_string()))?;

    Ok(rows.into_iter().map(|r| r.code).collect())
}

/// Fetch permission codes granted to a user through their roles
pub async fn get_user_permissions(
    pool: &Pool<Postgres>,
    user_id: i64,
) -> Result<Vec<String>, String> {
    let rows = sqlx::query_as::<_, CodeRow>(
        "SELECT DISTINCT p.code
         FROM auth_schema.user_roles ur
         JOIN auth_schema.role_permissions rp ON ur.role_id = rp.role_id
         JOIN auth_schema.permissions p ON rp.permission_id = p.id
         WHERE ur.user_id = $1
         ORDER BY p.code",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_fetch_user_permissions", error = e.to_string()))?;

    Ok(rows.into_iter().map(|r| r.code).collect())
}

/// Assign a role to a user (with audit trail of who assigned it)
pub async fn assign_role(
    pool: &Pool<Postgres>,
    user_id: i64,
    role_code: &str,
    assigned_by: Option<i64>,
) -> Result<(), String> {
    let role = sqlx::query_as::<_, SmallIdRow>(
        "SELECT id FROM auth_schema.roles WHERE code = $1",
    )
    .bind(role_code)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("auth.role_not_found", role_code = role_code))?;

    sqlx::query(
        "INSERT INTO auth_schema.user_roles (user_id, role_id, assigned_by)
         VALUES ($1, $2, $3)
         ON CONFLICT (user_id, role_id) DO NOTHING",
    )
    .bind(user_id)
    .bind(role.id)
    .bind(assigned_by)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_assign_role", error = e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(user_id),
        "ROLE_ASSIGNED",
        None,
        None,
        json!({ "role_code": role_code, "assigned_by": assigned_by }),
    )
    .await;

    Ok(())
}

/// Register a new user, assign initial role, save password history, and issue verification token
pub async fn register_user(
    pool: &Pool<Postgres>,
    req: &RegisterRequest,
    ip_address: Option<&str>,
) -> Result<RegisterResponse, String> {
    let password_hash = hash(&req.password, 10)
        .map_err(|e| crate::tr!("auth.failed_hash_password", error = e.to_string()))?;

    let user = sqlx::query_as::<_, IdUsernameRow>(
        "INSERT INTO auth_schema.users (username, email, phone, password_hash, full_name)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, username",
    )
    .bind(&req.username)
    .bind(&req.email)
    .bind(&req.phone)
    .bind(&password_hash)
    .bind(&req.full_name)
    .fetch_one(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_register_user", error = e.to_string()))?;

    // Record initial password in password_histories
    sqlx::query(
        "INSERT INTO auth_schema.password_histories (user_id, password_hash, changed_by_user_id, change_reason)
         VALUES ($1, $2, $1, 'INITIAL_SETUP')",
    )
    .bind(user.id)
    .bind(&password_hash)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_save_initial_password_history", error = e.to_string()))?;

    // Assign requested role or default to APPLICANT
    let role_code = req
        .role_code
        .as_deref()
        .unwrap_or("APPLICANT")
        .to_string();
    assign_role(pool, user.id, &role_code, Some(user.id)).await?;

    // Create verification token
    let verification_token = Uuid::new_v4().simple().to_string();
    let (channel, target) = if let Some(email) = &req.email {
        ("EMAIL", email.clone())
    } else if let Some(phone) = &req.phone {
        ("WHATSAPP", phone.clone())
    } else {
        ("EMAIL", req.username.clone())
    };
    let expires_at = Utc::now() + Duration::from_secs(24 * 60 * 60);

    sqlx::query(
        "INSERT INTO auth_schema.verification_tokens (user_id, token_hash, channel, target, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user.id)
    .bind(&verification_token)
    .bind(channel)
    .bind(&target)
    .bind(expires_at)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_create_verification_token", error = e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(user.id),
        "USER_REGISTERED",
        ip_address,
        None,
        json!({ "role_code": role_code, "channel": channel }),
    )
    .await;

    Ok(RegisterResponse {
        user_id: user.id,
        username: user.username,
        is_verified: false,
        verification_token,
        role_code,
    })
}

/// Verify a user account using a verification token
pub async fn verify_account(
    pool: &Pool<Postgres>,
    token: &str,
    ip_address: Option<&str>,
) -> Result<(), String> {
    let row = sqlx::query_as::<_, VerificationTokenRow>(
        "SELECT id, user_id, expires_at, verified_at
         FROM auth_schema.verification_tokens
         WHERE token_hash = $1",
    )
    .bind(token)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("auth.invalid_verification_token"))?;

    if row.verified_at.is_some() {
        return Err(crate::tr!("auth.verification_token_already_used"));
    }

    if Utc::now() > row.expires_at {
        return Err(crate::tr!("auth.verification_token_expired"));
    }

    sqlx::query("UPDATE auth_schema.verification_tokens SET verified_at = NOW() WHERE id = $1")
        .bind(row.id)
        .execute(pool)
        .await
        .map_err(|e| crate::tr!("auth.failed_mark_token_verified", error = e.to_string()))?;

    sqlx::query("UPDATE auth_schema.users SET is_verified = TRUE WHERE id = $1 AND deleted_at IS NULL")
        .bind(row.user_id)
        .execute(pool)
        .await
        .map_err(|e| crate::tr!("auth.failed_verify_user", error = e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(row.user_id),
        "ACCOUNT_VERIFIED",
        ip_address,
        None,
        json!({}),
    )
    .await;

    Ok(())
}

/// Login service - validates credentials, enforces lockout, populates roles, and creates session
pub async fn login(
    pool: &Pool<Postgres>,
    identifier: &str,
    password: &str,
    ip_address: &str,
) -> Result<LoginResponse, String> {
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, full_name, is_active, is_verified,
                failed_login_attempts, locked_until
         FROM auth_schema.users
         WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
           AND deleted_at IS NULL",
    )
    .bind(identifier)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("auth.user_not_found_credentials"))?;

    if let Some(locked_until) = user.locked_until {
        if Utc::now() < locked_until {
            return Err(crate::tr!("auth.account_locked"));
        }
    }

    let password_valid = verify(password, &user.password_hash)
        .map_err(|e| crate::tr!("auth.password_verification_error", error = e.to_string()))?;

    if !password_valid {
        let next_attempts = user.failed_login_attempts + 1;
        let lock_until = if next_attempts >= MAX_FAILED_LOGIN_ATTEMPTS {
            Some(Utc::now() + Duration::from_secs((LOCKOUT_DURATION_MINUTES * 60) as u64))
        } else {
            None
        };

        let _ = sqlx::query(
            "UPDATE auth_schema.users
             SET failed_login_attempts = $1, locked_until = $2
             WHERE id = $3",
        )
        .bind(next_attempts)
        .bind(lock_until)
        .bind(user.id)
        .execute(pool)
        .await;

        let _ = record_audit_log(
            pool,
            Some(user.id),
            "LOGIN_FAILED",
            Some(ip_address),
            None,
            json!({ "failed_attempts": next_attempts, "locked": lock_until.is_some() }),
        )
        .await;

        return Err(crate::tr!("auth.invalid_credentials"));
    }

    if !user.is_active {
        return Err(crate::tr!("auth.account_disabled"));
    }

    if !user.is_verified {
        return Err(crate::tr!("auth.account_not_verified"));
    }

    // Reset failed login counter and update last_login_at
    sqlx::query(
        "UPDATE auth_schema.users
         SET failed_login_attempts = 0, locked_until = NULL, last_login_at = NOW()
         WHERE id = $1",
    )
    .bind(user.id)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_update_login_state", error = e.to_string()))?;

    let role_codes = get_user_roles(pool, user.id).await?;

    // Create session using UUID matching auth_schema.user_sessions.id
    let session_id = Uuid::new_v4();
    let refresh_token_plain = format!("{}:{}", user.id, session_id);
    let refresh_token_hash = hash(&refresh_token_plain, 10)
        .map_err(|e| crate::tr!("auth.failed_hash_refresh_token", error = e.to_string()))?;
    let expires_at = Utc::now() + Duration::from_secs(30 * 24 * 60 * 60);

    sqlx::query(
        "INSERT INTO auth_schema.user_sessions (id, user_id, refresh_token_hash, ip_address, expires_at, last_used_at)
         VALUES ($1, $2, $3, $4::INET, $5, NOW())",
    )
    .bind(session_id)
    .bind(user.id)
    .bind(&refresh_token_hash)
    .bind(ip_address)
    .bind(expires_at)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_create_session", error = e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(user.id),
        "LOGIN_SUCCESS",
        Some(ip_address),
        None,
        json!({ "session_id": session_id.to_string() }),
    )
    .await;

    Ok(LoginResponse {
        user_id: user.id,
        username: user.username,
        full_name: user.full_name,
        email: user.email,
        role_codes,
        session_token: refresh_token_hash,
    })
}

/// Refresh session - rotates refresh token, tracks replaced_by_session_id, and detects reuse
pub async fn refresh_session(
    pool: &Pool<Postgres>,
    refresh_token: &str,
    ip_address: &str,
) -> Result<LoginResponse, String> {
    let session = sqlx::query_as::<_, SessionRow>(
        "SELECT id, user_id, refresh_token_hash, revoked_at, expires_at, replaced_by_session_id
         FROM auth_schema.user_sessions
         WHERE refresh_token_hash = $1",
    )
    .bind(refresh_token)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("auth.invalid_or_expired_refresh_token"))?;

    // Detect refresh token reuse: revoke all active sessions for the user
    if session.revoked_at.is_some() || session.replaced_by_session_id.is_some() {
        let _ = logout_user(pool, session.user_id).await;
        let _ = record_audit_log(
            pool,
            Some(session.user_id),
            "REFRESH_TOKEN_REUSE_DETECTED",
            Some(ip_address),
            None,
            json!({ "session_id": session.id.to_string() }),
        )
        .await;
        return Err(crate::tr!("auth.invalid_or_expired_refresh_token"));
    }

    if Utc::now() > session.expires_at {
        return Err(crate::tr!("auth.invalid_or_expired_refresh_token"));
    }

    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, full_name, is_active, is_verified,
                failed_login_attempts, locked_until
         FROM auth_schema.users
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(session.user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?;

    if !user.is_active {
        return Err(crate::tr!("auth.account_disabled"));
    }

    let role_codes = get_user_roles(pool, user.id).await?;

    // Create new session first so replaced_by_session_id FK is valid
    let new_session_id = Uuid::new_v4();
    let new_refresh_token_plain = format!("{}:{}", session.user_id, new_session_id);
    let new_refresh_token_hash = hash(&new_refresh_token_plain, 10)
        .map_err(|e| crate::tr!("auth.failed_hash_refresh_token", error = e.to_string()))?;
    let expires_at = Utc::now() + Duration::from_secs(30 * 24 * 60 * 60);

    sqlx::query(
        "INSERT INTO auth_schema.user_sessions (id, user_id, refresh_token_hash, ip_address, expires_at, last_used_at)
         VALUES ($1, $2, $3, $4::INET, $5, NOW())",
    )
    .bind(new_session_id)
    .bind(session.user_id)
    .bind(&new_refresh_token_hash)
    .bind(ip_address)
    .bind(expires_at)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_create_session", error = e.to_string()))?;

    // Revoke old session and link to the replacement session
    sqlx::query(
        "UPDATE auth_schema.user_sessions
         SET revoked_at = NOW(), last_used_at = NOW(), replaced_by_session_id = $2
         WHERE id = $1",
    )
    .bind(session.id)
    .bind(new_session_id)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_update_session", error = e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(session.user_id),
        "SESSION_REFRESHED",
        Some(ip_address),
        None,
        json!({ "old_session_id": session.id.to_string(), "new_session_id": new_session_id.to_string() }),
    )
    .await;

    Ok(LoginResponse {
        user_id: session.user_id,
        username: user.username,
        full_name: user.full_name,
        email: user.email,
        role_codes,
        session_token: new_refresh_token_hash,
    })
}

/// Force logout - revoke all active sessions for a user
pub async fn logout_user(pool: &Pool<Postgres>, user_id: i64) -> Result<(), String> {
    sqlx::query(
        "UPDATE auth_schema.user_sessions
         SET revoked_at = NOW()
         WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_logout", error = e.to_string()))?;

    let _ = record_audit_log(pool, Some(user_id), "LOGOUT", None, None, json!({})).await;

    Ok(())
}

/// Password change service (enforces password history check and logs audit)
pub async fn change_password(
    pool: &Pool<Postgres>,
    user_id: i64,
    current_password: &str,
    new_password: &str,
) -> Result<(), String> {
    let user = sqlx::query_as::<_, PasswordHashRow>(
        "SELECT password_hash FROM auth_schema.users WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("auth.user_not_found"))?;

    let is_current_valid = verify(current_password, &user.password_hash)
        .map_err(|e| crate::tr!("auth.password_verification_error", error = e.to_string()))?;

    if !is_current_valid {
        return Err(crate::tr!("auth.current_password_incorrect"));
    }

    if is_password_in_history(pool, user_id, new_password).await? {
        return Err("New password must not reuse recent passwords".to_string());
    }

    let new_password_hash = hash(new_password, 10)
        .map_err(|e| format!("Failed to hash new password: {}", e))?;

    sqlx::query(
        "UPDATE auth_schema.users
         SET password_hash = $1, must_change_password = FALSE, password_changed_at = NOW()
         WHERE id = $2",
    )
    .bind(&new_password_hash)
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_update_password", error = e.to_string()))?;

    sqlx::query(
        "INSERT INTO auth_schema.password_histories (user_id, password_hash, changed_by_user_id, change_reason)
         VALUES ($1, $2, $1, 'USER_CHANGE')",
    )
    .bind(user_id)
    .bind(&new_password_hash)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to save password history: {}", e))?;

    let _ = record_audit_log(
        pool,
        Some(user_id),
        "PASSWORD_CHANGED",
        None,
        None,
        json!({ "reason": "USER_CHANGE" }),
    )
    .await;

    Ok(())
}

/// Request a password reset token
pub async fn request_password_reset(
    pool: &Pool<Postgres>,
    identifier: &str,
    channel: &str,
    ip_address: &str,
) -> Result<PasswordResetTokenResponse, String> {
    let user = sqlx::query_as::<_, IdUsernameRow>(
        "SELECT id, username
         FROM auth_schema.users
         WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
           AND deleted_at IS NULL AND is_active = TRUE",
    )
    .bind(identifier)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("auth.user_not_found"))?;

    let reset_token = Uuid::new_v4().simple().to_string();
    let expires_at = Utc::now() + Duration::from_secs(60 * 60); // 1 hour

    sqlx::query(
        "INSERT INTO auth_schema.password_reset_tokens (user_id, token_hash, channel, expires_at, requested_ip)
         VALUES ($1, $2, $3, $4, $5::INET)",
    )
    .bind(user.id)
    .bind(&reset_token)
    .bind(channel)
    .bind(expires_at)
    .bind(ip_address)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_create_password_reset_token", error = e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(user.id),
        "PASSWORD_RESET_REQUESTED",
        Some(ip_address),
        None,
        json!({ "channel": channel }),
    )
    .await;

    Ok(PasswordResetTokenResponse {
        reset_token,
        channel: channel.to_string(),
        expires_at: expires_at.to_rfc3339(),
    })
}

/// Confirm password reset using token, enforce password history, and revoke active sessions
pub async fn confirm_password_reset(
    pool: &Pool<Postgres>,
    token: &str,
    new_password: &str,
    ip_address: &str,
) -> Result<(), String> {
    let row = sqlx::query_as::<_, ResetTokenRow>(
        "SELECT id, user_id, expires_at, used_at
         FROM auth_schema.password_reset_tokens
         WHERE token_hash = $1",
    )
    .bind(token)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?
    .ok_or_else(|| "Invalid password reset token".to_string())?;

    if row.used_at.is_some() {
        return Err(crate::tr!("auth.password_reset_token_used"));
    }

    if Utc::now() > row.expires_at {
        return Err(crate::tr!("auth.password_reset_token_expired"));
    }

    if is_password_in_history(pool, row.user_id, new_password).await? {
        return Err("New password must not reuse recent passwords".to_string());
    }

    let new_password_hash = hash(new_password, 10)
        .map_err(|e| format!("Failed to hash new password: {}", e))?;

    sqlx::query(
        "UPDATE auth_schema.users
         SET password_hash = $1, must_change_password = FALSE, password_changed_at = NOW(),
             failed_login_attempts = 0, locked_until = NULL
         WHERE id = $2",
    )
    .bind(&new_password_hash)
    .bind(row.user_id)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("auth.failed_reset_password", error = e.to_string()))?;

    sqlx::query("UPDATE auth_schema.password_reset_tokens SET used_at = NOW() WHERE id = $1")
        .bind(row.id)
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to mark reset token used: {}", e))?;

    sqlx::query(
        "INSERT INTO auth_schema.password_histories (user_id, password_hash, changed_by_user_id, change_reason)
         VALUES ($1, $2, $1, 'FORGOT_PASSWORD')",
    )
    .bind(row.user_id)
    .bind(&new_password_hash)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to save password history: {}", e))?;

    logout_user(pool, row.user_id).await?;

    let _ = record_audit_log(
        pool,
        Some(row.user_id),
        "PASSWORD_RESET_COMPLETED",
        Some(ip_address),
        None,
        json!({}),
    )
    .await;

    Ok(())
}

/// Check if password is in history (prevent reuse)
pub async fn is_password_in_history(
    pool: &Pool<Postgres>,
    user_id: i64,
    plain_password: &str,
) -> Result<bool, String> {
    let histories = sqlx::query_as::<_, PasswordHashRow>(
        "SELECT password_hash
         FROM auth_schema.password_histories
         WHERE user_id = $1
         ORDER BY created_at DESC
         LIMIT 5",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| crate::tr!("auth.query_error", error = e.to_string()))?;

    for row in histories {
        if verify(plain_password, &row.password_hash).unwrap_or(false) {
            return Ok(true);
        }
    }

    Ok(false)
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: i64,
    username: String,
    email: Option<String>,
    password_hash: String,
    full_name: String,
    is_active: bool,
    is_verified: bool,
    failed_login_attempts: i16,
    locked_until: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct IdUsernameRow {
    id: i64,
    username: String,
}

#[derive(sqlx::FromRow)]
struct SmallIdRow {
    id: i16,
}

#[derive(sqlx::FromRow)]
struct CodeRow {
    code: String,
}

#[derive(sqlx::FromRow)]
struct PasswordHashRow {
    password_hash: String,
}

#[derive(sqlx::FromRow)]
struct VerificationTokenRow {
    id: i64,
    user_id: i64,
    expires_at: DateTime<Utc>,
    verified_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct ResetTokenRow {
    id: i64,
    user_id: i64,
    expires_at: DateTime<Utc>,
    used_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    id: Uuid,
    user_id: i64,
    #[allow(dead_code)]
    refresh_token_hash: String,
    revoked_at: Option<DateTime<Utc>>,
    expires_at: DateTime<Utc>,
    replaced_by_session_id: Option<Uuid>,
}
