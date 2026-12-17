use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres, types::chrono};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::auth::{
    CodeRow, IdUsernameRow, PasswordHashRow, ResetTokenRow, SessionRow, SmallIdRow, UserRow,
    VerificationTokenRow,
};
#[allow(unused_imports)]
pub use crate::utils::jwt::{JwtClaims, issue_access_token, verify_access_token};
use crate::utils::password::{hash_password, verify_password};

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role_code: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RegisterResponse {
    pub user_id: i64,
    pub username: String,
    pub is_verified: bool,
    pub verification_token: String,
    pub role_code: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub identifier: String,
    pub password: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PasswordResetTokenResponse {
    pub reset_token: String,
    pub channel: String,
    pub expires_at: String,
}

#[derive(Debug, Serialize, ToSchema, Clone, sqlx::FromRow)]
pub struct MenuItem {
    pub id: i16,
    pub parent_id: Option<i16>,
    pub code: String,
    pub label: String,
    pub path: String,
    pub icon: String,
    #[sqlx(rename = "menu_group")]
    pub group: String,
    pub sort_order: i16,
    pub is_active: bool,
    #[sqlx(skip)]
    #[schema(no_recursion)]
    pub children: Vec<MenuItem>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserMenusResponse {
    pub user_id: i64,
    pub role_codes: Vec<String>,
    pub menus: Vec<MenuItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpsertMenuRequest {
    pub code: String,
    pub label: String,
    pub path: String,
    pub parent_id: Option<i16>,
    pub icon: Option<String>,
    pub group: Option<String>,
    pub sort_order: Option<i16>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateMenuRequest {
    pub label: Option<String>,
    pub path: Option<String>,
    pub parent_id: Option<i16>,
    pub clear_parent: Option<bool>,
    pub icon: Option<String>,
    pub group: Option<String>,
    pub sort_order: Option<i16>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignRoleMenusRequest {
    pub role_code: String,
    pub menu_codes: Vec<String>,
}

fn build_menu_tree(flat: Vec<MenuItem>) -> Vec<MenuItem> {
    let present_ids: std::collections::HashSet<i16> = flat.iter().map(|m| m.id).collect();
    let mut children_map: HashMap<Option<i16>, Vec<MenuItem>> = HashMap::new();
    for mut item in flat {
        item.children.clear();
        // Promote orphaned submenus (whose parent is inactive or not assigned to the user's roles) to root.
        let effective_parent = item.parent_id.filter(|pid| present_ids.contains(pid));
        children_map.entry(effective_parent).or_default().push(item);
    }

    fn attach(
        parent_id: Option<i16>,
        map: &mut HashMap<Option<i16>, Vec<MenuItem>>,
    ) -> Vec<MenuItem> {
        let mut items = map.remove(&parent_id).unwrap_or_default();
        items.sort_by_key(|m| (m.sort_order, m.id));
        for item in &mut items {
            item.children = attach(Some(item.id), map);
        }
        items
    }

    attach(None, &mut children_map)
}

pub async fn register_user(
    pool: &Pool<Postgres>,
    req: &RegisterRequest,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<RegisterResponse, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let password_hash = hash_password(&req.password).map_err(AppError::bad_request)?;
    let role_code = req
        .role_code
        .as_deref()
        .unwrap_or("APPLICANT")
        .trim()
        .to_uppercase();

    let user = sqlx::query_as::<_, IdUsernameRow>(
        r#"
        INSERT INTO auth_schema.users (username, email, phone, password_hash, full_name)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, username
        "#,
    )
    .bind(req.username.trim())
    .bind(req.email.as_deref().map(str::trim))
    .bind(req.phone.as_deref().map(str::trim))
    .bind(&password_hash)
    .bind(req.full_name.trim())
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        let msg = e.to_string();
        if msg.contains("duplicate key") || msg.contains("unique constraint") {
            AppError::conflict("Username, email, or phone is already registered")
        } else {
            AppError::database(msg)
        }
    })?;

    sqlx::query(
        r#"
        INSERT INTO auth_schema.password_histories (user_id, password_hash, changed_by_user_id, change_reason)
        VALUES ($1, $2, $1, 'INITIAL_SETUP')
        "#,
    )
    .bind(user.id)
    .bind(&password_hash)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let role = sqlx::query_as::<_, SmallIdRow>("SELECT id FROM auth_schema.roles WHERE code = $1")
        .bind(&role_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::bad_request(format!("Unknown role code: {}", role_code)))?;

    sqlx::query(
        r#"
        INSERT INTO auth_schema.user_roles (user_id, role_id)
        VALUES ($1, $2)
        ON CONFLICT (user_id, role_id) DO NOTHING
        "#,
    )
    .bind(user.id)
    .bind(role.id)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let verification_token = Uuid::new_v4().to_string();
    let expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(24 * 3600),
    );
    let target = req
        .email
        .as_deref()
        .or(req.phone.as_deref())
        .unwrap_or(&user.username)
        .to_string();
    let channel = if req.email.is_some() {
        "EMAIL"
    } else if req.phone.is_some() {
        "WHATSAPP"
    } else {
        "EMAIL"
    };

    sqlx::query(
        r#"
        INSERT INTO auth_schema.verification_tokens (user_id, token_hash, channel, target, expires_at)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(user.id)
    .bind(&verification_token)
    .bind(channel)
    .bind(&target)
    .bind(expires_at)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(user.id),
        "USER_REGISTERED",
        ip_address,
        user_agent,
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

pub async fn verify_account(
    pool: &Pool<Postgres>,
    token: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<(), AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let row = sqlx::query_as::<_, VerificationTokenRow>(
        r#"
        SELECT id, user_id, expires_at, verified_at
        FROM auth_schema.verification_tokens
        WHERE token_hash = $1
        "#,
    )
    .bind(token)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::bad_request("Invalid verification token"))?;

    if row.verified_at.is_some() {
        return Err(AppError::bad_request("Verification token already used"));
    }
    if row.expires_at < chrono::Utc::now() {
        return Err(AppError::bad_request("Verification token expired"));
    }

    sqlx::query("UPDATE auth_schema.verification_tokens SET verified_at = NOW() WHERE id = $1")
        .bind(row.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    sqlx::query("UPDATE auth_schema.users SET is_verified = TRUE WHERE id = $1")
        .bind(row.user_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(row.user_id),
        "ACCOUNT_VERIFIED",
        ip_address,
        user_agent,
    )
    .await;

    Ok(())
}

pub async fn login(
    pool: &Pool<Postgres>,
    identifier: &str,
    password: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<LoginResponse, AppError> {
    let user = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, username, email, password_hash, full_name, is_active, is_verified,
               failed_login_attempts, locked_until
        FROM auth_schema.users
        WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
          AND deleted_at IS NULL
        "#,
    )
    .bind(identifier.trim())
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("User not found"))?;

    if !user.is_active {
        return Err(AppError::forbidden("Account is disabled"));
    }
    if !user.is_verified {
        return Err(AppError::forbidden("Account is not verified"));
    }
    if let Some(locked_until) = user.locked_until
        && locked_until > chrono::Utc::now()
    {
        return Err(AppError::forbidden("Account is temporarily locked"));
    }

    if !verify_password(password, &user.password_hash).unwrap_or(false) {
        let attempts = user.failed_login_attempts + 1;
        let lock_until = if attempts >= 5 {
            Some(chrono::DateTime::<chrono::Utc>::from(
                std::time::SystemTime::now() + std::time::Duration::from_secs(15 * 60),
            ))
        } else {
            None
        };
        let _ = sqlx::query(
            r#"
            UPDATE auth_schema.users
            SET failed_login_attempts = $2, locked_until = $3
            WHERE id = $1
            "#,
        )
        .bind(user.id)
        .bind(attempts)
        .bind(lock_until)
        .execute(pool)
        .await;

        let _ = record_audit_log(pool, Some(user.id), "LOGIN_FAILED", ip_address, user_agent).await;

        return Err(AppError::unauthorized("Invalid credentials"));
    }

    sqlx::query(
        r#"
        UPDATE auth_schema.users
        SET failed_login_attempts = 0, locked_until = NULL, last_login_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(user.id)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let roles = get_user_roles(pool, user.id)
        .await
        .map_err(AppError::database)?;

    let session_id = Uuid::new_v4();
    let refresh_token = Uuid::new_v4().to_string();
    let refresh_expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(7 * 24 * 3600),
    );

    sqlx::query(
        r#"
        INSERT INTO auth_schema.user_sessions (id, user_id, refresh_token_hash, device_info, ip_address, expires_at, last_used_at)
        VALUES ($1, $2, $3, $4, $5::inet, $6, NOW())
        "#,
    )
    .bind(session_id)
    .bind(user.id)
    .bind(&refresh_token)
    .bind(user_agent)
    .bind(ip_address)
    .bind(refresh_expires_at)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let (access_token, expires_in) =
        issue_access_token(user.id, &user.username, &user.full_name, &roles, session_id)
            .map_err(AppError::internal)?;

    let _ = record_audit_log(pool, Some(user.id), "LOGIN_SUCCESS", ip_address, user_agent).await;

    Ok(LoginResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in,
    })
}

pub async fn refresh_session(
    pool: &Pool<Postgres>,
    refresh_token: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<LoginResponse, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let session = sqlx::query_as::<_, SessionRow>(
        r#"
        SELECT id, user_id, refresh_token_hash, revoked_at, expires_at, replaced_by_session_id
        FROM auth_schema.user_sessions
        WHERE refresh_token_hash = $1
        "#,
    )
    .bind(refresh_token)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::unauthorized("Invalid refresh token"))?;

    if session.revoked_at.is_some() || session.replaced_by_session_id.is_some() {
        return Err(AppError::unauthorized("Refresh token has been revoked"));
    }
    if session.expires_at < chrono::Utc::now() {
        return Err(AppError::unauthorized("Refresh token expired"));
    }

    let user = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, username, email, password_hash, full_name, is_active, is_verified,
               failed_login_attempts, locked_until
        FROM auth_schema.users
        WHERE id = $1 AND deleted_at IS NULL
        "#,
    )
    .bind(session.user_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::unauthorized("User not found"))?;

    if !user.is_active {
        return Err(AppError::forbidden("Account is disabled"));
    }

    let new_session_id = Uuid::new_v4();
    let new_refresh_token = Uuid::new_v4().to_string();
    let refresh_expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(7 * 24 * 3600),
    );

    sqlx::query(
        r#"
        INSERT INTO auth_schema.user_sessions (id, user_id, refresh_token_hash, device_info, ip_address, expires_at, last_used_at)
        VALUES ($1, $2, $3, $4, $5::inet, $6, NOW())
        "#,
    )
    .bind(new_session_id)
    .bind(user.id)
    .bind(&new_refresh_token)
    .bind(user_agent)
    .bind(ip_address)
    .bind(refresh_expires_at)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    sqlx::query(
        r#"
        UPDATE auth_schema.user_sessions
        SET revoked_at = NOW(), replaced_by_session_id = $2
        WHERE id = $1
        "#,
    )
    .bind(session.id)
    .bind(new_session_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let roles = get_user_roles(pool, user.id)
        .await
        .map_err(AppError::database)?;

    let (access_token, expires_in) = issue_access_token(
        user.id,
        &user.username,
        &user.full_name,
        &roles,
        new_session_id,
    )
    .map_err(AppError::internal)?;

    Ok(LoginResponse {
        access_token,
        refresh_token: new_refresh_token,
        token_type: "Bearer".to_string(),
        expires_in,
    })
}

pub async fn logout_user(pool: &Pool<Postgres>, user_id: i64) -> Result<(), String> {
    sqlx::query(
        r#"
        UPDATE auth_schema.user_sessions
        SET revoked_at = NOW()
        WHERE user_id = $1 AND revoked_at IS NULL
        "#,
    )
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn is_password_in_history(
    pool: &Pool<Postgres>,
    user_id: i64,
    new_password: &str,
) -> Result<bool, String> {
    let rows = sqlx::query_as::<_, PasswordHashRow>(
        r#"
        SELECT password_hash
        FROM auth_schema.password_histories
        WHERE user_id = $1
        ORDER BY created_at DESC
        LIMIT 5
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows
        .iter()
        .any(|row| verify_password(new_password, &row.password_hash).unwrap_or(false)))
}

pub async fn change_password(
    pool: &Pool<Postgres>,
    user_id: i64,
    current_password: &str,
    new_password: &str,
) -> Result<(), String> {
    let row = sqlx::query_as::<_, PasswordHashRow>(
        "SELECT password_hash FROM auth_schema.users WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "User not found".to_string())?;

    if !verify_password(current_password, &row.password_hash).unwrap_or(false) {
        return Err("Current password is incorrect".to_string());
    }

    if is_password_in_history(pool, user_id, new_password).await? {
        return Err("New password cannot reuse recent passwords".to_string());
    }

    let new_hash = hash_password(new_password)?;
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    sqlx::query(
        r#"
        UPDATE auth_schema.users
        SET password_hash = $2, password_changed_at = NOW(), must_change_password = FALSE
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .bind(&new_hash)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query(
        r#"
        INSERT INTO auth_schema.password_histories (user_id, password_hash, changed_by_user_id, change_reason)
        VALUES ($1, $2, $1, 'USER_CHANGE')
        "#,
    )
    .bind(user_id)
    .bind(&new_hash)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn request_password_reset(
    pool: &Pool<Postgres>,
    identifier: &str,
    channel: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<PasswordResetTokenResponse, AppError> {
    let user = sqlx::query_as::<_, IdUsernameRow>(
        r#"
        SELECT id, username
        FROM auth_schema.users
        WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
          AND deleted_at IS NULL
        "#,
    )
    .bind(identifier.trim())
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("User not found"))?;

    let reset_token = Uuid::new_v4().to_string();
    let expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(3600),
    );
    let channel = channel.trim().to_uppercase();

    sqlx::query(
        r#"
        INSERT INTO auth_schema.password_reset_tokens (user_id, token_hash, channel, expires_at, requested_ip)
        VALUES ($1, $2, $3, $4, $5::inet)
        "#,
    )
    .bind(user.id)
    .bind(&reset_token)
    .bind(&channel)
    .bind(expires_at)
    .bind(ip_address)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let _ = record_audit_log(
        pool,
        Some(user.id),
        "PASSWORD_RESET_REQUESTED",
        ip_address,
        user_agent,
    )
    .await;

    Ok(PasswordResetTokenResponse {
        reset_token,
        channel,
        expires_at: expires_at.to_rfc3339(),
    })
}

pub async fn confirm_password_reset(
    pool: &Pool<Postgres>,
    token: &str,
    new_password: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let row = sqlx::query_as::<_, ResetTokenRow>(
        r#"
        SELECT id, user_id, expires_at, used_at
        FROM auth_schema.password_reset_tokens
        WHERE token_hash = $1
        "#,
    )
    .bind(token)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Invalid password reset token".to_string())?;

    if row.used_at.is_some() {
        return Err("Password reset token already used".to_string());
    }
    if row.expires_at < chrono::Utc::now() {
        return Err("Password reset token expired".to_string());
    }

    if is_password_in_history(pool, row.user_id, new_password).await? {
        return Err("New password cannot reuse recent passwords".to_string());
    }

    let new_hash = hash_password(new_password)?;

    sqlx::query("UPDATE auth_schema.password_reset_tokens SET used_at = NOW() WHERE id = $1")
        .bind(row.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    sqlx::query(
        r#"
        UPDATE auth_schema.users
        SET password_hash = $2, password_changed_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(row.user_id)
    .bind(&new_hash)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query(
        r#"
        INSERT INTO auth_schema.password_histories (user_id, password_hash, changed_by_user_id, change_reason)
        VALUES ($1, $2, $1, 'FORGOT_PASSWORD')
        "#,
    )
    .bind(row.user_id)
    .bind(&new_hash)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    tx.commit().await.map_err(|e| e.to_string())?;

    let _ = record_audit_log(
        pool,
        Some(row.user_id),
        "PASSWORD_RESET_CONFIRMED",
        ip_address,
        user_agent,
    )
    .await;

    Ok(())
}

pub async fn assign_role(
    pool: &Pool<Postgres>,
    user_id: i64,
    role_code: &str,
    assigned_by: Option<i64>,
) -> Result<(), String> {
    let role = sqlx::query_as::<_, SmallIdRow>("SELECT id FROM auth_schema.roles WHERE code = $1")
        .bind(role_code)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Role '{}' not found", role_code))?;

    sqlx::query(
        r#"
        INSERT INTO auth_schema.user_roles (user_id, role_id, assigned_by)
        VALUES ($1, $2, $3)
        ON CONFLICT (user_id, role_id) DO NOTHING
        "#,
    )
    .bind(user_id)
    .bind(role.id)
    .bind(assigned_by)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

pub async fn get_user_roles(pool: &Pool<Postgres>, user_id: i64) -> Result<Vec<String>, String> {
    let rows = sqlx::query_as::<_, CodeRow>(
        r#"
        SELECT r.code
        FROM auth_schema.roles r
        JOIN auth_schema.user_roles ur ON ur.role_id = r.id
        WHERE ur.user_id = $1
        ORDER BY r.id ASC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|r| r.code).collect())
}

pub async fn get_user_permissions(
    pool: &Pool<Postgres>,
    user_id: i64,
) -> Result<Vec<String>, AppError> {
    let rows = sqlx::query_as::<_, CodeRow>(
        r#"
        SELECT DISTINCT p.code
        FROM auth_schema.permissions p
        JOIN auth_schema.role_permissions rp ON rp.permission_id = p.id
        JOIN auth_schema.user_roles ur ON ur.role_id = rp.role_id
        WHERE ur.user_id = $1
        ORDER BY p.code ASC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    Ok(rows.into_iter().map(|r| r.code).collect())
}

pub async fn get_menus_for_roles_db(
    pool: &Pool<Postgres>,
    role_codes: &[String],
) -> Result<Vec<MenuItem>, AppError> {
    if role_codes.is_empty() {
        return Ok(Vec::new());
    }
    let flat = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT DISTINCT m.id, m.parent_id, m.code, m.label, m.path, m.icon, m.menu_group, m.sort_order, m.is_active
        FROM auth_schema.menus m
        JOIN auth_schema.role_menus rm ON rm.menu_id = m.id
        JOIN auth_schema.roles r ON r.id = rm.role_id
        WHERE m.is_active = TRUE
          AND r.code = ANY($1)
        ORDER BY m.sort_order ASC, m.id ASC
        "#,
    )
    .bind(role_codes)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    Ok(build_menu_tree(flat))
}

pub async fn list_menus(pool: &Pool<Postgres>) -> Result<Vec<MenuItem>, AppError> {
    sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT id, parent_id, code, label, path, icon, menu_group, sort_order, is_active
        FROM auth_schema.menus
        ORDER BY sort_order ASC, id ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

pub async fn list_menu_tree(pool: &Pool<Postgres>) -> Result<Vec<MenuItem>, AppError> {
    let flat = list_menus(pool).await?;
    Ok(build_menu_tree(flat))
}

pub async fn get_menu_by_id(pool: &Pool<Postgres>, id: i16) -> Result<MenuItem, String> {
    sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT id, parent_id, code, label, path, icon, menu_group, sort_order, is_active
        FROM auth_schema.menus
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| format!("Menu {} not found", id))
}

pub async fn upsert_menu(
    pool: &Pool<Postgres>,
    req: &UpsertMenuRequest,
) -> Result<MenuItem, String> {
    sqlx::query_as::<_, MenuItem>(
        r#"
        INSERT INTO auth_schema.menus (code, label, path, parent_id, icon, menu_group, sort_order, is_active)
        VALUES ($1, $2, $3, $4, COALESCE($5, 'circle'), COALESCE($6, 'Umum'), COALESCE($7, 0), COALESCE($8, TRUE))
        ON CONFLICT (code) DO UPDATE SET
            label = EXCLUDED.label,
            path = EXCLUDED.path,
            parent_id = EXCLUDED.parent_id,
            icon = EXCLUDED.icon,
            menu_group = EXCLUDED.menu_group,
            sort_order = EXCLUDED.sort_order,
            is_active = EXCLUDED.is_active,
            updated_at = NOW()
        RETURNING id, parent_id, code, label, path, icon, menu_group, sort_order, is_active
        "#,
    )
    .bind(req.code.trim())
    .bind(req.label.trim())
    .bind(req.path.trim())
    .bind(req.parent_id)
    .bind(req.icon.as_deref())
    .bind(req.group.as_deref())
    .bind(req.sort_order)
    .bind(req.is_active)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn update_menu(
    pool: &Pool<Postgres>,
    id: i16,
    req: &UpdateMenuRequest,
) -> Result<MenuItem, String> {
    let clear_parent = req.clear_parent.unwrap_or(false);
    sqlx::query_as::<_, MenuItem>(
        r#"
        UPDATE auth_schema.menus
        SET
            label = COALESCE($2, label),
            path = COALESCE($3, path),
            parent_id = CASE WHEN $4 THEN NULL ELSE COALESCE($5, parent_id) END,
            icon = COALESCE($6, icon),
            menu_group = COALESCE($7, menu_group),
            sort_order = COALESCE($8, sort_order),
            is_active = COALESCE($9, is_active),
            updated_at = NOW()
        WHERE id = $1
        RETURNING id, parent_id, code, label, path, icon, menu_group, sort_order, is_active
        "#,
    )
    .bind(id)
    .bind(req.label.as_deref())
    .bind(req.path.as_deref())
    .bind(clear_parent)
    .bind(req.parent_id)
    .bind(req.icon.as_deref())
    .bind(req.group.as_deref())
    .bind(req.sort_order)
    .bind(req.is_active)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| format!("Menu {} not found", id))
}

pub async fn delete_menu(pool: &Pool<Postgres>, id: i16) -> Result<(), String> {
    let res = sqlx::query("DELETE FROM auth_schema.menus WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    if res.rows_affected() == 0 {
        return Err(format!("Menu {} not found", id));
    }
    Ok(())
}

pub async fn assign_role_menus(
    pool: &Pool<Postgres>,
    req: &AssignRoleMenusRequest,
) -> Result<(), AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let role = sqlx::query_as::<_, SmallIdRow>("SELECT id FROM auth_schema.roles WHERE code = $1")
        .bind(&req.role_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found(format!("Role '{}' not found", req.role_code)))?;

    sqlx::query("DELETE FROM auth_schema.role_menus WHERE role_id = $1")
        .bind(role.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    for code in &req.menu_codes {
        if let Some(menu) =
            sqlx::query_as::<_, SmallIdRow>("SELECT id FROM auth_schema.menus WHERE code = $1")
                .bind(code)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|e| AppError::database(e.to_string()))?
        {
            sqlx::query(
                r#"
                INSERT INTO auth_schema.role_menus (role_id, menu_id)
                VALUES ($1, $2)
                ON CONFLICT (role_id, menu_id) DO NOTHING
                "#,
            )
            .bind(role.id)
            .bind(menu.id)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        }
    }

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;
    Ok(())
}

pub async fn record_audit_log(
    pool: &Pool<Postgres>,
    user_id: Option<i64>,
    event_type: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<(), String> {
    sqlx::query(
        r#"
        INSERT INTO auth_schema.auth_audit_logs (user_id, event_type, ip_address, user_agent)
        VALUES ($1, $2, $3::inet, $4)
        "#,
    )
    .bind(user_id)
    .bind(event_type)
    .bind(ip_address)
    .bind(user_agent)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_menu(id: i16, parent_id: Option<i16>, code: &str, sort_order: i16) -> MenuItem {
        MenuItem {
            id,
            parent_id,
            code: code.to_string(),
            label: code.to_string(),
            path: format!("/{code}"),
            icon: "circle".to_string(),
            group: "Umum".to_string(),
            sort_order,
            is_active: true,
            children: Vec::new(),
        }
    }

    #[test]
    fn build_menu_tree_nests_children_and_promotes_orphans() {
        let tree = build_menu_tree(vec![
            sample_menu(1, None, "ppdb", 10),
            sample_menu(2, Some(1), "ppdb_periods", 11),
            sample_menu(3, Some(99), "orphan_submenu", 20),
        ]);

        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].code, "ppdb");
        assert_eq!(tree[0].children.len(), 1);
        assert_eq!(tree[0].children[0].code, "ppdb_periods");
        assert_eq!(tree[1].code, "orphan_submenu");
    }
}
