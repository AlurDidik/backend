use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres, types::chrono};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::auth::{MeRow, VerifyUserRow};
use crate::utils::auth_guard::session_cache;
use crate::utils::pagination::{PaginatedResponse, normalize_pagination};
use crate::utils::token::{generate_opaque_token, hash_token_sha256};

macro_rules! auth_sql {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/queries/auth/",
            $name
        ))
    };
}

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
    pub remember_me: bool,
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
pub type PaginatedSessionsResponse = PaginatedResponse<UserSessionItem>;
pub type PaginatedAuditLogsResponse = PaginatedResponse<AuditLogItem>;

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
    let row = sqlx::query_as::<_, MeRow>(auth_sql!("get_me.sql"))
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
    let user = sqlx::query_as::<_, VerifyUserRow>(auth_sql!("find_verify_user.sql"))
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

    let raw_token = generate_opaque_token();
    let token_hash = hash_token_sha256(&raw_token);
    let expires_at = chrono::DateTime::<chrono::Utc>::from(
        std::time::SystemTime::now() + std::time::Duration::from_secs(24 * 3600),
    );

    sqlx::query(auth_sql!("insert_verification_token.sql"))
        .bind(user.id)
        .bind(&token_hash)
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
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<PaginatedSessionsResponse, AppError> {
    let (page, page_size, offset) = normalize_pagination(page, per_page);

    let raw_total: i64 = sqlx::query_scalar(auth_sql!("count_user_sessions.sql"))
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let items = sqlx::query_as::<_, UserSessionItem>(auth_sql!("list_user_sessions.sql"))
        .bind(user_id)
        .bind(i64::from(page_size))
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(PaginatedResponse::new(
        "/api/v1/auth/sessions",
        items,
        page,
        page_size,
        raw_total,
        &[],
    ))
}

pub async fn revoke_user_session(
    pool: &Pool<Postgres>,
    user_id: i64,
    session_id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query(auth_sql!("revoke_user_session.sql"))
        .bind(session_id)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Session not found"));
    }
    session_cache().invalidate_session(&session_id.to_string());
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

    let raw_total: i64 = sqlx::query_scalar(auth_sql!("count_users.sql"))
        .bind(&pattern)
        .bind(is_active)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let items = sqlx::query_as::<_, AdminUserItem>(auth_sql!("list_users.sql"))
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
    let item = sqlx::query_as::<_, AdminUserItem>(auth_sql!("update_user_status.sql"))
        .bind(user_id)
        .bind(req.is_active)
        .bind(req.is_verified)
        .bind(unlock)
        .bind(actor_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found("User not found"))?;

    if req.is_active == Some(false) {
        session_cache().invalidate_user(user_id);
    }

    Ok(item)
}

pub async fn soft_delete_user(
    pool: &Pool<Postgres>,
    user_id: i64,
    actor_id: i64,
) -> Result<(), AppError> {
    let res = sqlx::query(auth_sql!("soft_delete_user.sql"))
        .bind(user_id)
        .bind(actor_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("User not found"));
    }
    session_cache().invalidate_user(user_id);
    Ok(())
}

pub async fn list_roles(pool: &Pool<Postgres>) -> Result<Vec<RoleItem>, AppError> {
    sqlx::query_as::<_, RoleItem>(auth_sql!("list_roles.sql"))
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))
}

pub async fn list_permissions(pool: &Pool<Postgres>) -> Result<Vec<PermissionItem>, AppError> {
    sqlx::query_as::<_, PermissionItem>(auth_sql!("list_permissions.sql"))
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

    let role_exists: Option<(i16,)> = sqlx::query_as(auth_sql!("find_role_by_id.sql"))
        .bind(role_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    if role_exists.is_none() {
        return Err(AppError::not_found("Role not found"));
    }

    sqlx::query(auth_sql!("delete_role_permissions.sql"))
        .bind(role_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    for code in &req.permission_codes {
        let perm: Option<(i16,)> = sqlx::query_as(auth_sql!("find_permission_by_code.sql"))
            .bind(code)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        if let Some((perm_id,)) = perm {
            sqlx::query(auth_sql!("insert_role_permission.sql"))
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
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<PaginatedAuditLogsResponse, AppError> {
    let trimmed_event = event_type.map(str::trim).filter(|s| !s.is_empty());
    let (page, page_size, offset) = normalize_pagination(page, per_page);

    let raw_total: i64 = sqlx::query_scalar(auth_sql!("count_audit_logs.sql"))
        .bind(user_id)
        .bind(trimmed_event)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let items = sqlx::query_as::<_, AuditLogItem>(auth_sql!("list_audit_logs.sql"))
        .bind(user_id)
        .bind(trimmed_event)
        .bind(i64::from(page_size))
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let mut extra_params = Vec::new();
    if let Some(uid) = user_id {
        extra_params.push(("user_id", uid.to_string()));
    }
    if let Some(ev) = trimmed_event {
        extra_params.push(("event_type", ev.to_string()));
    }

    Ok(PaginatedResponse::new(
        "/api/v1/auth/audit-logs",
        items,
        page,
        page_size,
        raw_total,
        &extra_params,
    ))
}
