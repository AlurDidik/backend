use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres, types::chrono};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::auth::{MeRow, VerifyUserRow};
use crate::utils::pagination::{PaginatedResponse, normalize_pagination};

#[derive(Debug, Serialize, ToSchema)]
pub struct MeResponse {
    pub user_id: i64,
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub must_change_password: bool,
    pub role_codes: Vec<String>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ResendVerificationRequest {
    pub identifier: String,
    pub channel: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResendVerificationResponse {
    pub verification_token: String,
    pub channel: String,
    pub expires_at: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct UserSessionItem {
    pub id: String,
    pub device_info: Option<String>,
    pub ip_address: Option<String>,
    pub expires_at: String,
    pub last_used_at: Option<String>,
    pub revoked_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdminUserItem {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub failed_login_attempts: i16,
    pub locked_until: Option<String>,
    pub last_login_at: Option<String>,
    pub created_at: String,
}

pub type PaginatedUsersResponse = PaginatedResponse<AdminUserItem>;

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserStatusRequest {
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
    pub unlock: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct RoleItem {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct PermissionItem {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignRolePermissionsRequest {
    pub permission_codes: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AuditLogItem {
    pub id: i64,
    pub user_id: Option<i64>,
    pub event_type: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: String,
}

pub async fn get_me(pool: &Pool<Postgres>, user_id: i64) -> Result<MeResponse, AppError> {
    let row = sqlx::query_as::<_, MeRow>(
        r#"
        SELECT id, username, full_name, email, phone, is_active, is_verified, must_change_password
        FROM auth_schema.users
        WHERE id = $1 AND deleted_at IS NULL
        "#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("User not found"))?;

    let role_codes = crate::services::auth_service::get_user_roles(pool, user_id)
        .await
        .map_err(AppError::database)?;
    let permissions = crate::services::auth_service::get_user_permissions(pool, user_id).await?;

    Ok(MeResponse {
        user_id: row.id,
        username: row.username,
        full_name: row.full_name,
        email: row.email,
        phone: row.phone,
        is_active: row.is_active,
        is_verified: row.is_verified,
        must_change_password: row.must_change_password,
        role_codes,
        permissions,
    })
}

pub async fn resend_verification_token(
    pool: &Pool<Postgres>,
    req: &ResendVerificationRequest,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<ResendVerificationResponse, AppError> {
    let user = sqlx::query_as::<_, VerifyUserRow>(
        r#"
        SELECT id, username, email, phone, is_verified
        FROM auth_schema.users
        WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
          AND deleted_at IS NULL
        "#,
    )
    .bind(&req.identifier)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("User not found"))?;

    if user.is_verified {
        return Err(AppError::bad_request("Account is already verified"));
    }

    let channel = req
        .channel
        .as_deref()
        .map(str::to_uppercase)
        .unwrap_or_else(|| "EMAIL".to_string());
    let target = match channel.as_str() {
        "WHATSAPP" | "SMS" => user.phone.unwrap_or_else(|| user.username.clone()),
        _ => user.email.unwrap_or_else(|| user.username.clone()),
    };

    let raw_token = Uuid::new_v4().to_string();
    let expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(24 * 3600),
    );

    sqlx::query(
        r#"
        INSERT INTO auth_schema.verification_tokens (user_id, token_hash, channel, target, expires_at)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(user.id)
    .bind(&raw_token)
    .bind(&channel)
    .bind(&target)
    .bind(expires_at)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let _ = crate::services::auth_service::record_audit_log(
        pool,
        Some(user.id),
        "VERIFICATION_RESENT",
        ip_address,
        user_agent,
    )
    .await;

    Ok(ResendVerificationResponse {
        verification_token: raw_token,
        channel,
        expires_at: expires_at.to_rfc3339(),
    })
}

pub async fn list_user_sessions(
    pool: &Pool<Postgres>,
    user_id: i64,
) -> Result<Vec<UserSessionItem>, AppError> {
    sqlx::query_as::<_, UserSessionItem>(
        r#"
        SELECT
            id::text AS id,
            device_info,
            HOST(ip_address) AS ip_address,
            expires_at::text AS expires_at,
            last_used_at::text AS last_used_at,
            revoked_at::text AS revoked_at,
            created_at::text AS created_at
        FROM auth_schema.user_sessions
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

pub async fn revoke_user_session(
    pool: &Pool<Postgres>,
    user_id: i64,
    session_id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query(
        r#"
        UPDATE auth_schema.user_sessions
        SET revoked_at = NOW()
        WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL
        "#,
    )
    .bind(session_id)
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Session not found"));
    }
    Ok(())
}

pub async fn list_users(
    pool: &Pool<Postgres>,
    search: Option<&str>,
    is_active: Option<bool>,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<PaginatedUsersResponse, AppError> {
    let trimmed_search = search.map(str::trim).filter(|s| !s.is_empty());
    let pattern = trimmed_search.map(|s| format!("%{}%", s));
    let (page, page_size, offset) = normalize_pagination(page, per_page);

    let raw_total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM auth_schema.users
        WHERE deleted_at IS NULL
          AND ($1::text IS NULL OR username ILIKE $1 OR full_name ILIKE $1 OR email ILIKE $1)
          AND ($2::boolean IS NULL OR is_active = $2)
        "#,
    )
    .bind(&pattern)
    .bind(is_active)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let items = sqlx::query_as::<_, AdminUserItem>(
        r#"
        SELECT
            id,
            username,
            full_name,
            email,
            phone,
            is_active,
            is_verified,
            failed_login_attempts,
            locked_until::text AS locked_until,
            last_login_at::text AS last_login_at,
            created_at::text AS created_at
        FROM auth_schema.users
        WHERE deleted_at IS NULL
          AND ($1::text IS NULL OR username ILIKE $1 OR full_name ILIKE $1 OR email ILIKE $1)
          AND ($2::boolean IS NULL OR is_active = $2)
        ORDER BY id DESC
        LIMIT $3 OFFSET $4
        "#,
    )
    .bind(&pattern)
    .bind(is_active)
    .bind(i64::from(page_size))
    .bind(offset)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let mut extra_params = Vec::new();
    if let Some(s) = trimmed_search {
        extra_params.push(("search", s.to_string()));
    }
    if let Some(active) = is_active {
        extra_params.push(("is_active", active.to_string()));
    }

    Ok(PaginatedResponse::new(
        "/api/v1/auth/users",
        items,
        page,
        page_size,
        raw_total,
        &extra_params,
    ))
}

pub async fn update_user_status(
    pool: &Pool<Postgres>,
    user_id: i64,
    req: &UpdateUserStatusRequest,
    actor_id: i64,
) -> Result<AdminUserItem, AppError> {
    let unlock = req.unlock.unwrap_or(false);
    let item = sqlx::query_as::<_, AdminUserItem>(
        r#"
        UPDATE auth_schema.users
        SET
            is_active = COALESCE($2, is_active),
            is_verified = COALESCE($3, is_verified),
            failed_login_attempts = CASE WHEN $4 THEN 0 ELSE failed_login_attempts END,
            locked_until = CASE WHEN $4 THEN NULL ELSE locked_until END,
            updated_by = $5
        WHERE id = $1 AND deleted_at IS NULL
        RETURNING
            id,
            username,
            full_name,
            email,
            phone,
            is_active,
            is_verified,
            failed_login_attempts,
            locked_until::text AS locked_until,
            last_login_at::text AS last_login_at,
            created_at::text AS created_at
        "#,
    )
    .bind(user_id)
    .bind(req.is_active)
    .bind(req.is_verified)
    .bind(unlock)
    .bind(actor_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("User not found"))?;

    Ok(item)
}

pub async fn soft_delete_user(
    pool: &Pool<Postgres>,
    user_id: i64,
    actor_id: i64,
) -> Result<(), AppError> {
    let res = sqlx::query(
        r#"
        UPDATE auth_schema.users
        SET deleted_at = NOW(), is_active = FALSE, updated_by = $2
        WHERE id = $1 AND deleted_at IS NULL
        "#,
    )
    .bind(user_id)
    .bind(actor_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("User not found"));
    }
    Ok(())
}

pub async fn list_roles(pool: &Pool<Postgres>) -> Result<Vec<RoleItem>, AppError> {
    sqlx::query_as::<_, RoleItem>(
        r#"
        SELECT id, code, name, description
        FROM auth_schema.roles
        ORDER BY id ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

pub async fn list_permissions(pool: &Pool<Postgres>) -> Result<Vec<PermissionItem>, AppError> {
    sqlx::query_as::<_, PermissionItem>(
        r#"
        SELECT id, code, name, description
        FROM auth_schema.permissions
        ORDER BY id ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

pub async fn assign_role_permissions(
    pool: &Pool<Postgres>,
    role_id: i16,
    req: &AssignRolePermissionsRequest,
) -> Result<(), AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let role_exists: Option<(i16,)> =
        sqlx::query_as("SELECT id FROM auth_schema.roles WHERE id = $1")
            .bind(role_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

    if role_exists.is_none() {
        return Err(AppError::not_found("Role not found"));
    }

    sqlx::query("DELETE FROM auth_schema.role_permissions WHERE role_id = $1")
        .bind(role_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    for code in &req.permission_codes {
        let perm: Option<(i16,)> =
            sqlx::query_as("SELECT id FROM auth_schema.permissions WHERE code = $1")
                .bind(code)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;

        if let Some((perm_id,)) = perm {
            sqlx::query(
                r#"
                INSERT INTO auth_schema.role_permissions (role_id, permission_id)
                VALUES ($1, $2)
                ON CONFLICT (role_id, permission_id) DO NOTHING
                "#,
            )
            .bind(role_id)
            .bind(perm_id)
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

pub async fn list_audit_logs(
    pool: &Pool<Postgres>,
    user_id: Option<i64>,
    event_type: Option<&str>,
    limit: Option<i64>,
) -> Result<Vec<AuditLogItem>, AppError> {
    let limit = limit.unwrap_or(100).clamp(1, 500);
    sqlx::query_as::<_, AuditLogItem>(
        r#"
        SELECT
            id,
            user_id,
            event_type,
            HOST(ip_address) AS ip_address,
            user_agent,
            created_at::text AS created_at
        FROM auth_schema.auth_audit_logs
        WHERE ($1::bigint IS NULL OR user_id = $1)
          AND ($2::text IS NULL OR event_type = $2)
        ORDER BY created_at DESC
        LIMIT $3
        "#,
    )
    .bind(user_id)
    .bind(event_type)
    .bind(limit)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}
