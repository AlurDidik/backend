/// Authentication Service for auth_schema
/// Handles user authentication, password management, sessions, and password reset

use bcrypt::{hash, verify};
use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Duration, Utc};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

/// Request body for login
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub identifier: String, // username or email
    pub password: String,
    pub ip_address: String,
}

/// Response body for successful login
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user_id: i64,
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub role_codes: Vec<String>,
    pub session_token: String, // refresh token hash
}

/// Login service - validates credentials and creates session
pub async fn login(
    pool: &Pool<Postgres>,
    identifier: &str,
    password: &str,
    ip_address: &str,
) -> Result<LoginResponse, String> {
    // Try to find user by username or email
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, full_name, is_active, is_verified
         FROM auth_schema.users
         WHERE username = $1 OR email = $1",
    )
    .bind(identifier)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Query error: {}", e))?
    .ok_or_else(|| "User not found. Please check your credentials.".to_string())?;

    // Verify password
    let password_valid = verify(password, &user.password_hash)
        .map_err(|e| format!("Password verification error: {}", e))?;

    if !password_valid {
        return Err("Invalid credentials".to_string());
    }

    if !user.is_active {
        return Err("Account is disabled".to_string());
    }

    if !user.is_verified {
        return Err("Account not verified".to_string());
    }

    // Create session using UUID matching auth_schema.user_sessions.id
    let session_id = Uuid::new_v4();
    let refresh_token_plain = format!("{}:{}", user.id, session_id);
    let refresh_token_hash = hash(&refresh_token_plain, 10)
        .map_err(|e| format!("Failed to hash refresh token: {}", e))?;
    let expires_at = Utc::now() + Duration::days(30);

    sqlx::query(
        "INSERT INTO auth_schema.user_sessions (id, user_id, refresh_token_hash, ip_address, expires_at)
         VALUES ($1, $2, $3, $4::INET, $5)",
    )
    .bind(session_id)
    .bind(user.id)
    .bind(&refresh_token_hash)
    .bind(ip_address)
    .bind(expires_at)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create session: {}", e))?;

    Ok(LoginResponse {
        user_id: user.id,
        username: user.username,
        full_name: user.full_name,
        email: user.email,
        role_codes: vec![], // Will be fetched separately if needed
        session_token: refresh_token_hash,
    })
}

/// Refresh session - validates refresh token and creates new session
pub async fn refresh_session(
    pool: &Pool<Postgres>,
    refresh_token: &str,
    ip_address: &str,
) -> Result<LoginResponse, String> {
    // Find active session with matching refresh token hash
    let session = sqlx::query_as::<_, SessionRow>(
        "SELECT id, user_id, refresh_token_hash, revoked_at, expires_at
         FROM auth_schema.user_sessions
         WHERE refresh_token_hash = $1 AND revoked_at IS NULL",
    )
    .bind(refresh_token)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Query error: {}", e))?
    .ok_or_else(|| "Invalid or expired refresh token".to_string())?;

    // Check if session expired
    if Utc::now() > session.expires_at {
        return Err("Session expired".to_string());
    }

    // Revoke old session and create new one
    sqlx::query("UPDATE auth_schema.user_sessions SET revoked_at = NOW() WHERE id = $1")
        .bind(session.id)
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to revoke session: {}", e))?;

    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, full_name, is_active, is_verified
         FROM auth_schema.users
         WHERE id = $1",
    )
    .bind(session.user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Failed to fetch user: {}", e))?;

    // Create new session
    let new_session_id = Uuid::new_v4();
    let new_refresh_token_plain = format!("{}:{}", session.user_id, new_session_id);
    let new_refresh_token_hash = hash(&new_refresh_token_plain, 10)
        .map_err(|e| format!("Failed to hash new refresh token: {}", e))?;
    let expires_at = Utc::now() + Duration::days(30);

    sqlx::query(
        "INSERT INTO auth_schema.user_sessions (id, user_id, refresh_token_hash, ip_address, expires_at)
         VALUES ($1, $2, $3, $4::INET, $5)",
    )
    .bind(new_session_id)
    .bind(session.user_id)
    .bind(&new_refresh_token_hash)
    .bind(ip_address)
    .bind(expires_at)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create new session: {}", e))?;

    Ok(LoginResponse {
        user_id: session.user_id,
        username: user.username,
        full_name: user.full_name,
        email: user.email,
        role_codes: vec![],
        session_token: new_refresh_token_hash,
    })
}

/// Force logout - revoke all sessions for a user
pub async fn logout_user(pool: &Pool<Postgres>, user_id: i64) -> Result<(), String> {
    sqlx::query(
        "UPDATE auth_schema.user_sessions
         SET revoked_at = NOW()
         WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to logout: {}", e))?;

    Ok(())
}

/// Password change service
pub async fn change_password(
    pool: &Pool<Postgres>,
    user_id: i64,
    current_password: &str,
    new_password: &str,
) -> Result<(), String> {
    // Get current user password hash
    let user = sqlx::query_as::<_, PasswordHashRow>(
        "SELECT password_hash FROM auth_schema.users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Failed to fetch user: {}", e))?
    .ok_or_else(|| "User not found".to_string())?;

    // Verify current password
    let is_current_valid = verify(current_password, &user.password_hash)
        .map_err(|e| format!("Password verification error: {}", e))?;

    if !is_current_valid {
        return Err("Current password is incorrect".to_string());
    }

    // Hash new password
    let new_password_hash = hash(new_password, 10)
        .map_err(|e| format!("Failed to hash new password: {}", e))?;

    // Update password and set must_change_password flag false
    sqlx::query(
        "UPDATE auth_schema.users
         SET password_hash = $1, must_change_password = FALSE, password_changed_at = NOW()
         WHERE id = $2",
    )
    .bind(&new_password_hash)
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to update password: {}", e))?;

    // Add previous password to password history
    sqlx::query(
        "INSERT INTO auth_schema.password_histories (user_id, password_hash, change_reason)
         VALUES ($1, $2, 'USER_CHANGE')",
    )
    .bind(user_id)
    .bind(&user.password_hash)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to save password history: {}", e))?;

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
    .map_err(|e| format!("Query error: {}", e))?;

    for row in histories {
        if verify(plain_password, &row.password_hash).unwrap_or(false) {
            return Ok(true);
        }
    }

    Ok(false)
}

/// User row struct for database queries
#[derive(sqlx::FromRow)]
struct UserRow {
    id: i64,
    username: String,
    email: Option<String>,
    password_hash: String,
    full_name: String,
    is_active: bool,
    is_verified: bool,
}

#[derive(sqlx::FromRow)]
struct PasswordHashRow {
    password_hash: String,
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    id: Uuid,
    user_id: i64,
    #[allow(dead_code)]
    refresh_token_hash: String,
    #[allow(dead_code)]
    revoked_at: Option<DateTime<Utc>>,
    expires_at: DateTime<Utc>,
}
