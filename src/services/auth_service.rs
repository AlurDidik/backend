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
use crate::utils::auth_guard::session_cache;
#[allow(unused_imports)]
pub use crate::utils::jwt::{JwtClaims, issue_access_token, verify_access_token};
use crate::utils::password::{hash_password_async, verify_password_async};
use crate::utils::token::{generate_opaque_token, hash_token_sha256};
use crate::utils::validation::{normalize_identifier, validate_email, validate_username};

macro_rules! auth_sql {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/queries/auth/",
            $name
        ))
    };
}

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
    #[serde(default, alias = "rememberMe")]
    pub remember_me: bool,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub refresh_expires_in: i64,
    pub remember_me: bool,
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

pub fn build_menu_tree(flat: Vec<MenuItem>) -> Vec<MenuItem> {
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

    let username = validate_username(&req.username)?;
    let email = req.email.as_deref().map(validate_email).transpose()?;
    let password_hash = hash_password_async(req.password.clone())
        .await
        .map_err(AppError::bad_request)?;
    let role_code = req
        .role_code
        .as_deref()
        .unwrap_or("APPLICANT")
        .trim()
        .to_uppercase();

    let user = sqlx::query_as::<_, IdUsernameRow>(auth_sql!("insert_user.sql"))
        .bind(&username)
        .bind(email.as_deref())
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

    sqlx::query(auth_sql!("insert_password_history_initial.sql"))
        .bind(user.id)
        .bind(&password_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let role = sqlx::query_as::<_, SmallIdRow>(auth_sql!("find_role_by_code.sql"))
        .bind(&role_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::bad_request(format!("Unknown role code: {}", role_code)))?;

    sqlx::query(auth_sql!("insert_user_role.sql"))
        .bind(user.id)
        .bind(role.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let verification_token = generate_opaque_token();
    let verification_token_hash = hash_token_sha256(&verification_token);
    let expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(24 * 3600),
    );
    let target = email
        .as_deref()
        .or(req.phone.as_deref())
        .unwrap_or(&user.username)
        .to_string();
    let channel = if email.is_some() {
        "EMAIL"
    } else if req.phone.is_some() {
        "WHATSAPP"
    } else {
        "EMAIL"
    };

    sqlx::query(auth_sql!("insert_verification_token.sql"))
        .bind(user.id)
        .bind(&verification_token_hash)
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

    let token_hash = hash_token_sha256(token.trim());
    let row = sqlx::query_as::<_, VerificationTokenRow>(auth_sql!("find_verification_token.sql"))
        .bind(&token_hash)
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

    sqlx::query(auth_sql!("mark_verification_token_used.sql"))
        .bind(row.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    sqlx::query(auth_sql!("mark_user_verified.sql"))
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

fn refresh_ttl_secs(remember_me: bool) -> u64 {
    if remember_me {
        let days = std::env::var("JWT_REMEMBER_ME_EXPIRES_DAYS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|&d| d > 0)
            .unwrap_or(30);
        days * 24 * 3600
    } else {
        let days = std::env::var("JWT_REFRESH_EXPIRES_DAYS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|&d| d > 0)
            .unwrap_or(7);
        days * 24 * 3600
    }
}

pub async fn login(
    pool: &Pool<Postgres>,
    identifier: &str,
    password: &str,
    remember_me: bool,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<LoginResponse, AppError> {
    let identifier = normalize_identifier(identifier);
    let user = sqlx::query_as::<_, UserRow>(auth_sql!("find_user_for_login.sql"))
        .bind(&identifier)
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

    if !verify_password_async(password.to_string(), user.password_hash.clone())
        .await
        .unwrap_or(false)
    {
        let attempts = user.failed_login_attempts + 1;
        let lock_until = if attempts >= 5 {
            Some(chrono::DateTime::<chrono::Utc>::from(
                std::time::SystemTime::now() + std::time::Duration::from_secs(15 * 60),
            ))
        } else {
            None
        };
        let _ = sqlx::query(auth_sql!("update_user_login_failure.sql"))
            .bind(user.id)
            .bind(attempts)
            .bind(lock_until)
            .execute(pool)
            .await;

        let _ = record_audit_log(pool, Some(user.id), "LOGIN_FAILED", ip_address, user_agent).await;

        return Err(AppError::unauthorized("Invalid credentials"));
    }

    sqlx::query(auth_sql!("update_user_login_success.sql"))
        .bind(user.id)
        .execute(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let roles = get_user_roles(pool, user.id)
        .await
        .map_err(AppError::database)?;
    let permissions = get_user_permissions(pool, user.id).await?;

    let session_id = Uuid::new_v4();
    let refresh_token = generate_opaque_token();
    let refresh_token_hash = hash_token_sha256(&refresh_token);
    let refresh_ttl = refresh_ttl_secs(remember_me);
    let refresh_expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(refresh_ttl),
    );

    sqlx::query(auth_sql!("insert_user_session.sql"))
        .bind(session_id)
        .bind(user.id)
        .bind(&refresh_token_hash)
        .bind(user_agent)
        .bind(ip_address)
        .bind(refresh_expires_at)
        .bind(remember_me)
        .execute(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let (access_token, expires_in) = issue_access_token(
        user.id,
        &user.username,
        &user.full_name,
        &roles,
        &permissions,
        session_id,
    )
    .map_err(AppError::internal)?;

    let _ = record_audit_log(pool, Some(user.id), "LOGIN_SUCCESS", ip_address, user_agent).await;

    Ok(LoginResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in,
        refresh_expires_in: refresh_ttl as i64,
        remember_me,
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

    let refresh_hash = hash_token_sha256(refresh_token.trim());
    let session = sqlx::query_as::<_, SessionRow>(auth_sql!("find_session_by_refresh_token.sql"))
        .bind(&refresh_hash)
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

    let user = sqlx::query_as::<_, UserRow>(auth_sql!("find_user_by_id.sql"))
        .bind(session.user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::unauthorized("User not found"))?;

    if !user.is_active {
        return Err(AppError::forbidden("Account is disabled"));
    }

    let remember_me = session.remember_me;
    let refresh_ttl = refresh_ttl_secs(remember_me);

    let new_session_id = Uuid::new_v4();
    let new_refresh_token = generate_opaque_token();
    let new_refresh_token_hash = hash_token_sha256(&new_refresh_token);
    let refresh_expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(refresh_ttl),
    );

    sqlx::query(auth_sql!("insert_user_session.sql"))
        .bind(new_session_id)
        .bind(user.id)
        .bind(&new_refresh_token_hash)
        .bind(user_agent)
        .bind(ip_address)
        .bind(refresh_expires_at)
        .bind(remember_me)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    sqlx::query(auth_sql!("revoke_and_replace_session.sql"))
        .bind(session.id)
        .bind(new_session_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    session_cache().invalidate_session(&session.id.to_string());

    let roles = get_user_roles(pool, user.id)
        .await
        .map_err(AppError::database)?;
    let permissions = get_user_permissions(pool, user.id).await?;

    let (access_token, expires_in) = issue_access_token(
        user.id,
        &user.username,
        &user.full_name,
        &roles,
        &permissions,
        new_session_id,
    )
    .map_err(AppError::internal)?;

    Ok(LoginResponse {
        access_token,
        refresh_token: new_refresh_token,
        token_type: "Bearer".to_string(),
        expires_in,
        refresh_expires_in: refresh_ttl as i64,
        remember_me,
    })
}

pub async fn logout_user(pool: &Pool<Postgres>, user_id: i64) -> Result<(), String> {
    sqlx::query(auth_sql!("logout_user_sessions.sql"))
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    session_cache().invalidate_user(user_id);
    Ok(())
}

pub async fn is_password_in_history(
    pool: &Pool<Postgres>,
    user_id: i64,
    new_password: &str,
) -> Result<bool, String> {
    let rows = sqlx::query_as::<_, PasswordHashRow>(auth_sql!("list_recent_password_hashes.sql"))
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

    for row in rows {
        if verify_password_async(new_password.to_string(), row.password_hash)
            .await
            .unwrap_or(false)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub async fn change_password(
    pool: &Pool<Postgres>,
    user_id: i64,
    current_password: &str,
    new_password: &str,
) -> Result<(), String> {
    let row = sqlx::query_as::<_, PasswordHashRow>(auth_sql!("find_user_password_hash.sql"))
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "User not found".to_string())?;

    if !verify_password_async(current_password.to_string(), row.password_hash)
        .await
        .unwrap_or(false)
    {
        return Err("Current password is incorrect".to_string());
    }

    if is_password_in_history(pool, user_id, new_password).await? {
        return Err("New password cannot reuse recent passwords".to_string());
    }

    let new_hash = hash_password_async(new_password.to_string()).await?;
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    sqlx::query(auth_sql!("update_user_password_change.sql"))
        .bind(user_id)
        .bind(&new_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    sqlx::query(auth_sql!("insert_password_history_change.sql"))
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
    let user = sqlx::query_as::<_, IdUsernameRow>(auth_sql!("find_user_by_identifier.sql"))
        .bind(identifier.trim())
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found("User not found"))?;

    let reset_token = generate_opaque_token();
    let reset_token_hash = hash_token_sha256(&reset_token);
    let expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(3600),
    );
    let channel = channel.trim().to_uppercase();

    sqlx::query(auth_sql!("insert_password_reset_token.sql"))
        .bind(user.id)
        .bind(&reset_token_hash)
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

    let token_hash = hash_token_sha256(token.trim());
    let row = sqlx::query_as::<_, ResetTokenRow>(auth_sql!("find_password_reset_token.sql"))
        .bind(&token_hash)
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

    let new_hash = hash_password_async(new_password.to_string()).await?;

    sqlx::query(auth_sql!("mark_password_reset_token_used.sql"))
        .bind(row.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    sqlx::query(auth_sql!("update_user_password_reset.sql"))
        .bind(row.user_id)
        .bind(&new_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    sqlx::query(auth_sql!("insert_password_history_reset.sql"))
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
    let role = sqlx::query_as::<_, SmallIdRow>(auth_sql!("find_role_by_code.sql"))
        .bind(role_code)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Role '{}' not found", role_code))?;

    sqlx::query(auth_sql!("assign_user_role.sql"))
        .bind(user_id)
        .bind(role.id)
        .bind(assigned_by)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

pub async fn get_user_roles(pool: &Pool<Postgres>, user_id: i64) -> Result<Vec<String>, String> {
    let rows = sqlx::query_as::<_, CodeRow>(auth_sql!("get_user_roles.sql"))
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
    let rows = sqlx::query_as::<_, CodeRow>(auth_sql!("get_user_permissions.sql"))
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
    let flat = sqlx::query_as::<_, MenuItem>(auth_sql!("get_menus_for_roles.sql"))
        .bind(role_codes)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(build_menu_tree(flat))
}

pub async fn list_menus(pool: &Pool<Postgres>) -> Result<Vec<MenuItem>, AppError> {
    sqlx::query_as::<_, MenuItem>(auth_sql!("list_menus.sql"))
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))
}

pub async fn list_menu_tree(pool: &Pool<Postgres>) -> Result<Vec<MenuItem>, AppError> {
    let flat = list_menus(pool).await?;
    Ok(build_menu_tree(flat))
}

pub async fn get_menu_by_id(pool: &Pool<Postgres>, id: i16) -> Result<MenuItem, String> {
    sqlx::query_as::<_, MenuItem>(auth_sql!("get_menu_by_id.sql"))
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
    sqlx::query_as::<_, MenuItem>(auth_sql!("upsert_menu.sql"))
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
    sqlx::query_as::<_, MenuItem>(auth_sql!("update_menu.sql"))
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
    let res = sqlx::query(auth_sql!("delete_menu.sql"))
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

    let role = sqlx::query_as::<_, SmallIdRow>(auth_sql!("find_role_by_code.sql"))
        .bind(&req.role_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found(format!("Role '{}' not found", req.role_code)))?;

    sqlx::query(auth_sql!("delete_role_menus.sql"))
        .bind(role.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    for code in &req.menu_codes {
        if let Some(menu) = sqlx::query_as::<_, SmallIdRow>(auth_sql!("find_menu_by_code.sql"))
            .bind(code)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
        {
            sqlx::query(auth_sql!("insert_role_menu.sql"))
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
    sqlx::query(auth_sql!("insert_audit_log.sql"))
        .bind(user_id)
        .bind(event_type)
        .bind(ip_address)
        .bind(user_agent)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Verify that the token's session ID is still active (not revoked, rotated, or expired) and the user is active.
pub async fn ensure_active_session(
    pool: &Pool<Postgres>,
    user_id: i64,
    session_id_str: &str,
) -> Result<(), AppError> {
    if session_cache().is_cached_valid(session_id_str, user_id) {
        return Ok(());
    }

    let session_id = Uuid::parse_str(session_id_str)
        .map_err(|_| AppError::unauthorized("Invalid session identifier in token"))?;

    let is_valid: Option<bool> = sqlx::query_scalar(auth_sql!("check_active_session.sql"))
        .bind(session_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    match is_valid {
        Some(true) => {
            session_cache().mark_valid(session_id_str, user_id);
            Ok(())
        }
        _ => Err(AppError::unauthorized(
            "Session has been revoked or expired",
        )),
    }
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

    #[test]
    fn login_request_parses_remember_me_and_computes_ttl() {
        let default_req: LoginRequest =
            serde_json::from_str(r#"{"identifier":"admin","password":"Password123!"}"#)
                .expect("deserialize default");
        assert!(!default_req.remember_me);

        let camel_req: LoginRequest = serde_json::from_str(
            r#"{"identifier":"admin","password":"Password123!","rememberMe":true}"#,
        )
        .expect("deserialize camelCase");
        assert!(camel_req.remember_me);

        assert_eq!(refresh_ttl_secs(false), 7 * 24 * 3600);
        assert_eq!(refresh_ttl_secs(true), 30 * 24 * 3600);
    }
}
