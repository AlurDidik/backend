use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres, types::chrono};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::auth::{MeRow, VerifyUserRow};
use crate::utils::auth_guard::session_cache;
use crate::utils::pagination::{PaginatedResponse, normalize_pagination};
use crate::utils::password::hash_password;
use crate::utils::token::{generate_opaque_token, hash_token_sha256};
use crate::utils::validation::{validate_email, validate_password_strength, validate_username};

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
pub type PaginatedRolesResponse = PaginatedResponse<RoleItem>;
pub type PaginatedPermissionsResponse = PaginatedResponse<PermissionItem>;

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserStatusRequest {
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
    pub unlock: Option<bool>,
}

#[derive(Debug, sqlx::FromRow)]
struct AdminUserDetailRow {
    id: i64,
    username: String,
    full_name: String,
    email: Option<String>,
    phone: Option<String>,
    is_active: bool,
    is_verified: bool,
    must_change_password: bool,
    failed_login_attempts: i16,
    locked_until: Option<String>,
    last_login_at: Option<String>,
    created_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminUserDetailResponse {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub must_change_password: bool,
    pub failed_login_attempts: i16,
    pub locked_until: Option<String>,
    pub last_login_at: Option<String>,
    pub created_at: String,
    pub role_codes: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdminCreateUserRequest {
    pub username: String,
    pub password: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role_codes: Option<Vec<String>>,
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
    pub must_change_password: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdminUpdateUserRequest {
    pub full_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
    pub must_change_password: Option<bool>,
    pub unlock: Option<bool>,
    pub role_codes: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignUserRolesRequest {
    pub role_codes: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdminResetUserPasswordRequest {
    pub new_password: String,
    pub must_change_password: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct RoleItem {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RoleDetailResponse {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub permission_codes: Vec<String>,
    pub menu_codes: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateRoleRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateRoleRequest {
    pub code: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct PermissionItem {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PermissionDetailResponse {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub role_codes: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePermissionRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdatePermissionRequest {
    pub code: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignPermissionRolesRequest {
    pub role_codes: Vec<String>,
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

async fn replace_user_roles_tx(
    tx: &mut sqlx::Transaction<'_, Postgres>,
    user_id: i64,
    role_codes: &[String],
    actor_id: i64,
) -> Result<Vec<String>, AppError> {
    sqlx::query(auth_sql!("delete_user_roles.sql"))
        .bind(user_id)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let mut assigned = Vec::new();
    for raw_code in role_codes {
        let code = raw_code.trim().to_uppercase();
        if code.is_empty() || assigned.contains(&code) {
            continue;
        }
        let role_id: Option<(i16,)> = sqlx::query_as(auth_sql!("find_role_by_code.sql"))
            .bind(&code)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let Some((role_id,)) = role_id else {
            return Err(AppError::bad_request(format!(
                "Unknown role code: {}",
                code
            )));
        };

        sqlx::query(auth_sql!("assign_user_role.sql"))
            .bind(user_id)
            .bind(role_id)
            .bind(actor_id)
            .execute(&mut **tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        assigned.push(code);
    }

    Ok(assigned)
}

fn build_user_detail(row: AdminUserDetailRow, role_codes: Vec<String>) -> AdminUserDetailResponse {
    AdminUserDetailResponse {
        id: row.id,
        username: row.username,
        full_name: row.full_name,
        email: row.email,
        phone: row.phone,
        is_active: row.is_active,
        is_verified: row.is_verified,
        must_change_password: row.must_change_password,
        failed_login_attempts: row.failed_login_attempts,
        locked_until: row.locked_until,
        last_login_at: row.last_login_at,
        created_at: row.created_at,
        role_codes,
    }
}

pub async fn get_admin_user_by_id(
    pool: &Pool<Postgres>,
    user_id: i64,
) -> Result<AdminUserDetailResponse, AppError> {
    let row = sqlx::query_as::<_, AdminUserDetailRow>(auth_sql!("get_admin_user_by_id.sql"))
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found("User not found"))?;

    let role_codes: Vec<String> = sqlx::query_scalar(auth_sql!("get_user_roles.sql"))
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(build_user_detail(row, role_codes))
}

fn normalize_optional_contact(
    raw_email: Option<&str>,
    raw_phone: Option<&str>,
) -> Result<(Option<String>, Option<String>), AppError> {
    let email = match raw_email.map(str::trim).filter(|s| !s.is_empty()) {
        Some(e) => Some(validate_email(e)?),
        None => None,
    };
    let phone = match raw_phone.map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) if p.len() > 30 => {
            return Err(AppError::bad_request("Phone must be at most 30 characters"));
        }
        Some(p) => Some(p.to_string()),
        None => None,
    };
    Ok((email, phone))
}

pub async fn admin_create_user(
    pool: &Pool<Postgres>,
    req: &AdminCreateUserRequest,
    actor_id: i64,
) -> Result<AdminUserDetailResponse, AppError> {
    let username = validate_username(&req.username)?;
    let full_name = req.full_name.trim().to_string();
    if full_name.is_empty() || full_name.len() > 150 {
        return Err(AppError::bad_request(
            "Full name must be between 1 and 150 characters",
        ));
    }
    validate_password_strength(&req.password, "password")?;
    let (email, phone) = normalize_optional_contact(req.email.as_deref(), req.phone.as_deref())?;

    let password_hash = hash_password(&req.password).map_err(AppError::bad_request)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let row = sqlx::query_as::<_, AdminUserDetailRow>(auth_sql!("admin_insert_user.sql"))
        .bind(&username)
        .bind(email.as_deref())
        .bind(phone.as_deref())
        .bind(&password_hash)
        .bind(&full_name)
        .bind(req.is_active.unwrap_or(true))
        .bind(req.is_verified.unwrap_or(true))
        .bind(req.must_change_password.unwrap_or(true))
        .bind(actor_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("duplicate key") || msg.contains("23505") {
                AppError::conflict("Username, email, or phone already exists")
            } else {
                AppError::database(msg)
            }
        })?;

    sqlx::query(auth_sql!("insert_password_history_initial.sql"))
        .bind(row.id)
        .bind(&password_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let role_codes = match req.role_codes.as_deref() {
        Some(codes) if !codes.is_empty() => {
            replace_user_roles_tx(&mut tx, row.id, codes, actor_id).await?
        }
        _ => Vec::new(),
    };

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(build_user_detail(row, role_codes))
}

pub async fn admin_update_user(
    pool: &Pool<Postgres>,
    user_id: i64,
    req: &AdminUpdateUserRequest,
    actor_id: i64,
) -> Result<AdminUserDetailResponse, AppError> {
    let full_name = match req.full_name.as_deref().map(str::trim) {
        Some(n) if n.is_empty() || n.len() > 150 => {
            return Err(AppError::bad_request(
                "Full name must be between 1 and 150 characters",
            ));
        }
        Some(n) => Some(n.to_string()),
        None => None,
    };
    let (email, phone) = normalize_optional_contact(req.email.as_deref(), req.phone.as_deref())?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let row = sqlx::query_as::<_, AdminUserDetailRow>(auth_sql!("admin_update_user.sql"))
        .bind(user_id)
        .bind(full_name.as_deref())
        .bind(email.as_deref())
        .bind(phone.as_deref())
        .bind(req.is_active)
        .bind(req.is_verified)
        .bind(req.must_change_password)
        .bind(req.unlock.unwrap_or(false))
        .bind(actor_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("duplicate key") || msg.contains("23505") {
                AppError::conflict("Email or phone already exists")
            } else {
                AppError::database(msg)
            }
        })?
        .ok_or_else(|| AppError::not_found("User not found"))?;

    let role_codes = if let Some(codes) = req.role_codes.as_deref() {
        replace_user_roles_tx(&mut tx, user_id, codes, actor_id).await?
    } else {
        sqlx::query_scalar(auth_sql!("get_user_roles.sql"))
            .bind(user_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
    };

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    session_cache().invalidate_user(user_id);
    Ok(build_user_detail(row, role_codes))
}

pub async fn assign_user_roles(
    pool: &Pool<Postgres>,
    user_id: i64,
    req: &AssignUserRolesRequest,
    actor_id: i64,
) -> Result<Vec<String>, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let exists: Option<(i64,)> = sqlx::query_as(auth_sql!("find_user_password_hash.sql"))
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;
    if exists.is_none() {
        return Err(AppError::not_found("User not found"));
    }

    let assigned = replace_user_roles_tx(&mut tx, user_id, &req.role_codes, actor_id).await?;
    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    session_cache().invalidate_user(user_id);
    Ok(assigned)
}

pub async fn admin_reset_user_password(
    pool: &Pool<Postgres>,
    user_id: i64,
    req: &AdminResetUserPasswordRequest,
    actor_id: i64,
) -> Result<(), AppError> {
    validate_password_strength(&req.new_password, "new_password")?;
    let password_hash = hash_password(&req.new_password).map_err(AppError::bad_request)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let res = sqlx::query(auth_sql!("admin_reset_user_password.sql"))
        .bind(user_id)
        .bind(&password_hash)
        .bind(req.must_change_password.unwrap_or(true))
        .bind(actor_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("User not found"));
    }

    sqlx::query(auth_sql!("insert_password_history_reset.sql"))
        .bind(user_id)
        .bind(&password_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    sqlx::query(auth_sql!("logout_user_sessions.sql"))
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    session_cache().invalidate_user(user_id);
    Ok(())
}

pub async fn list_roles(
    pool: &Pool<Postgres>,
    search: Option<&str>,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<PaginatedRolesResponse, AppError> {
    let trimmed_search = search.map(str::trim).filter(|s| !s.is_empty());
    let pattern = trimmed_search.map(|s| format!("%{}%", s));
    let (page, page_size, offset) = normalize_pagination(page, per_page);

    let raw_total: i64 = sqlx::query_scalar(auth_sql!("count_roles.sql"))
        .bind(&pattern)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let items = sqlx::query_as::<_, RoleItem>(auth_sql!("list_roles.sql"))
        .bind(&pattern)
        .bind(i64::from(page_size))
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let mut extra_params = Vec::new();
    if let Some(s) = trimmed_search {
        extra_params.push(("search", s.to_string()));
    }

    Ok(PaginatedResponse::new(
        "/api/v1/auth/roles",
        items,
        page,
        page_size,
        raw_total,
        &extra_params,
    ))
}

pub async fn get_role_by_id(
    pool: &Pool<Postgres>,
    role_id: i16,
) -> Result<RoleDetailResponse, AppError> {
    let role = sqlx::query_as::<_, RoleItem>(auth_sql!("get_role_by_id.sql"))
        .bind(role_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found("Role not found"))?;

    let permission_codes: Vec<String> =
        sqlx::query_scalar(auth_sql!("get_role_permission_codes.sql"))
            .bind(role_id)
            .fetch_all(pool)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

    let menu_codes: Vec<String> = sqlx::query_scalar(auth_sql!("get_role_menu_codes.sql"))
        .bind(role_id)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(RoleDetailResponse {
        id: role.id,
        code: role.code,
        name: role.name,
        description: role.description,
        permission_codes,
        menu_codes,
    })
}

pub async fn create_role(
    pool: &Pool<Postgres>,
    req: &CreateRoleRequest,
) -> Result<RoleItem, AppError> {
    let code = req.code.trim().to_uppercase();
    let name = req.name.trim().to_string();
    if code.is_empty() || code.len() > 40 {
        return Err(AppError::bad_request(
            "Role code must be between 1 and 40 characters",
        ));
    }
    if name.is_empty() || name.len() > 80 {
        return Err(AppError::bad_request(
            "Role name must be between 1 and 80 characters",
        ));
    }

    sqlx::query_as::<_, RoleItem>(auth_sql!("insert_role.sql"))
        .bind(&code)
        .bind(&name)
        .bind(req.description.as_deref().map(str::trim))
        .fetch_one(pool)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("duplicate key") || msg.contains("23505") {
                AppError::conflict(format!("Role code '{}' already exists", code))
            } else {
                AppError::database(msg)
            }
        })
}

pub async fn update_role(
    pool: &Pool<Postgres>,
    role_id: i16,
    req: &UpdateRoleRequest,
) -> Result<RoleItem, AppError> {
    let code = match req.code.as_deref().map(str::trim) {
        Some(c) if c.is_empty() || c.len() > 40 => {
            return Err(AppError::bad_request(
                "Role code must be between 1 and 40 characters",
            ));
        }
        Some(c) => Some(c.to_uppercase()),
        None => None,
    };
    let name = match req.name.as_deref().map(str::trim) {
        Some(n) if n.is_empty() || n.len() > 80 => {
            return Err(AppError::bad_request(
                "Role name must be between 1 and 80 characters",
            ));
        }
        Some(n) => Some(n.to_string()),
        None => None,
    };

    sqlx::query_as::<_, RoleItem>(auth_sql!("update_role.sql"))
        .bind(role_id)
        .bind(code.as_deref())
        .bind(name.as_deref())
        .bind(req.description.as_deref().map(str::trim))
        .fetch_optional(pool)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("duplicate key") || msg.contains("23505") {
                AppError::conflict("Role code already exists")
            } else {
                AppError::database(msg)
            }
        })?
        .ok_or_else(|| AppError::not_found("Role not found"))
}

pub async fn delete_role(pool: &Pool<Postgres>, role_id: i16) -> Result<(), AppError> {
    let existing = sqlx::query_as::<_, RoleItem>(auth_sql!("get_role_by_id.sql"))
        .bind(role_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found("Role not found"))?;

    if existing.code.eq_ignore_ascii_case("ADMIN") {
        return Err(AppError::bad_request(
            "Built-in ADMIN role cannot be deleted",
        ));
    }

    sqlx::query(auth_sql!("delete_role.sql"))
        .bind(role_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(())
}

pub async fn get_role_permissions(
    pool: &Pool<Postgres>,
    role_id: i16,
) -> Result<Vec<String>, AppError> {
    let exists: Option<(i16,)> = sqlx::query_as(auth_sql!("find_role_by_id.sql"))
        .bind(role_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;
    if exists.is_none() {
        return Err(AppError::not_found("Role not found"));
    }

    sqlx::query_scalar(auth_sql!("get_role_permission_codes.sql"))
        .bind(role_id)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))
}

pub async fn get_role_menus(
    pool: &Pool<Postgres>,
    role_id: i16,
    as_tree: bool,
) -> Result<Vec<crate::dtos::auth_dto::MenuItem>, AppError> {
    let exists: Option<(i16,)> = sqlx::query_as(auth_sql!("find_role_by_id.sql"))
        .bind(role_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;
    if exists.is_none() {
        return Err(AppError::not_found("Role not found"));
    }

    let flat =
        sqlx::query_as::<_, crate::dtos::auth_dto::MenuItem>(auth_sql!("get_role_menus_by_id.sql"))
            .bind(role_id)
            .fetch_all(pool)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

    if as_tree {
        Ok(crate::services::auth_service::build_menu_tree(flat))
    } else {
        Ok(flat)
    }
}

pub async fn list_permissions(
    pool: &Pool<Postgres>,
    search: Option<&str>,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<PaginatedPermissionsResponse, AppError> {
    let trimmed_search = search.map(str::trim).filter(|s| !s.is_empty());
    let pattern = trimmed_search.map(|s| format!("%{}%", s));
    let (page, page_size, offset) = normalize_pagination(page, per_page);

    let raw_total: i64 = sqlx::query_scalar(auth_sql!("count_permissions.sql"))
        .bind(&pattern)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let items = sqlx::query_as::<_, PermissionItem>(auth_sql!("list_permissions.sql"))
        .bind(&pattern)
        .bind(i64::from(page_size))
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let mut extra_params = Vec::new();
    if let Some(s) = trimmed_search {
        extra_params.push(("search", s.to_string()));
    }

    Ok(PaginatedResponse::new(
        "/api/v1/auth/permissions",
        items,
        page,
        page_size,
        raw_total,
        &extra_params,
    ))
}

pub async fn get_permission_by_id(
    pool: &Pool<Postgres>,
    permission_id: i16,
) -> Result<PermissionDetailResponse, AppError> {
    let perm = sqlx::query_as::<_, PermissionItem>(auth_sql!("get_permission_by_id.sql"))
        .bind(permission_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?
        .ok_or_else(|| AppError::not_found("Permission not found"))?;

    let role_codes: Vec<String> = sqlx::query_scalar(auth_sql!("get_permission_role_codes.sql"))
        .bind(permission_id)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(PermissionDetailResponse {
        id: perm.id,
        code: perm.code,
        name: perm.name,
        description: perm.description,
        role_codes,
    })
}

pub async fn create_permission(
    pool: &Pool<Postgres>,
    req: &CreatePermissionRequest,
) -> Result<PermissionItem, AppError> {
    let code = req.code.trim().to_lowercase();
    let name = req.name.trim().to_string();
    if code.is_empty() || code.len() > 80 {
        return Err(AppError::bad_request(
            "Permission code must be between 1 and 80 characters",
        ));
    }
    if name.is_empty() || name.len() > 120 {
        return Err(AppError::bad_request(
            "Permission name must be between 1 and 120 characters",
        ));
    }

    sqlx::query_as::<_, PermissionItem>(auth_sql!("insert_permission.sql"))
        .bind(&code)
        .bind(&name)
        .bind(req.description.as_deref().map(str::trim))
        .fetch_one(pool)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("duplicate key") || msg.contains("23505") {
                AppError::conflict(format!("Permission code '{}' already exists", code))
            } else {
                AppError::database(msg)
            }
        })
}

pub async fn update_permission(
    pool: &Pool<Postgres>,
    permission_id: i16,
    req: &UpdatePermissionRequest,
) -> Result<PermissionItem, AppError> {
    let code = match req.code.as_deref().map(str::trim) {
        Some(c) if c.is_empty() || c.len() > 80 => {
            return Err(AppError::bad_request(
                "Permission code must be between 1 and 80 characters",
            ));
        }
        Some(c) => Some(c.to_lowercase()),
        None => None,
    };
    let name = match req.name.as_deref().map(str::trim) {
        Some(n) if n.is_empty() || n.len() > 120 => {
            return Err(AppError::bad_request(
                "Permission name must be between 1 and 120 characters",
            ));
        }
        Some(n) => Some(n.to_string()),
        None => None,
    };

    sqlx::query_as::<_, PermissionItem>(auth_sql!("update_permission.sql"))
        .bind(permission_id)
        .bind(code.as_deref())
        .bind(name.as_deref())
        .bind(req.description.as_deref().map(str::trim))
        .fetch_optional(pool)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("duplicate key") || msg.contains("23505") {
                AppError::conflict("Permission code already exists")
            } else {
                AppError::database(msg)
            }
        })?
        .ok_or_else(|| AppError::not_found("Permission not found"))
}

pub async fn delete_permission(pool: &Pool<Postgres>, permission_id: i16) -> Result<(), AppError> {
    let res = sqlx::query(auth_sql!("delete_permission.sql"))
        .bind(permission_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Permission not found"));
    }

    Ok(())
}

pub async fn assign_permission_roles(
    pool: &Pool<Postgres>,
    permission_id: i16,
    req: &AssignPermissionRolesRequest,
) -> Result<(), AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let perm_exists = sqlx::query_as::<_, PermissionItem>(auth_sql!("get_permission_by_id.sql"))
        .bind(permission_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    if perm_exists.is_none() {
        return Err(AppError::not_found("Permission not found"));
    }

    sqlx::query(auth_sql!("delete_permission_roles.sql"))
        .bind(permission_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    for raw_code in &req.role_codes {
        let code = raw_code.trim().to_uppercase();
        if code.is_empty() {
            continue;
        }
        let role_id: Option<(i16,)> = sqlx::query_as(auth_sql!("find_role_by_code.sql"))
            .bind(&code)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let Some((role_id,)) = role_id else {
            return Err(AppError::bad_request(format!(
                "Unknown role code: {}",
                code
            )));
        };

        sqlx::query(auth_sql!("insert_role_permission.sql"))
            .bind(role_id)
            .bind(permission_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;
    Ok(())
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
