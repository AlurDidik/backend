/// Extended Authentication & IAM operations for auth_schema:
/// - Current user profile (`GET /me`)
/// - Session listing & per-session revocation
/// - Verification token resend
/// - Admin IAM (users, roles, permissions, audit logs)
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::types::chrono::Utc;
use sqlx::{Pool, Postgres};
use std::time::Duration;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::{get_user_permissions, get_user_roles, logout_user, record_audit_log};

fn db_err(e: sqlx::Error) -> String {
    crate::tr!("auth.query_error", error = e.to_string())
}

// ============================================================================
// 1. CURRENT USER PROFILE (/me)
// ============================================================================

#[derive(Debug, Serialize, Deserialize, ToSchema)]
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

#[derive(sqlx::FromRow)]
struct MeRow {
    id: i64,
    username: String,
    full_name: String,
    email: Option<String>,
    phone: Option<String>,
    is_active: bool,
    is_verified: bool,
    must_change_password: bool,
}

pub async fn get_me(pool: &Pool<Postgres>, user_id: i64) -> Result<MeResponse, String> {
    let row = sqlx::query_as::<_, MeRow>(
        "SELECT id, username, full_name, email, phone, is_active, is_verified, must_change_password
         FROM auth_schema.users
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(db_err)?
    .ok_or_else(|| crate::tr!("auth.user_not_found"))?;

    let role_codes = get_user_roles(pool, user_id).await?;
    let permissions = get_user_permissions(pool, user_id).await?;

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

// ============================================================================
// 2. SESSION MANAGEMENT & VERIFICATION RESEND
// ============================================================================

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct UserSessionItem {
    pub id: String,
    pub device_info: Option<String>,
    pub ip_address: Option<String>,
    pub expires_at: String,
    pub last_used_at: Option<String>,
    pub revoked_at: Option<String>,
    pub created_at: String,
}

pub async fn list_user_sessions(
    pool: &Pool<Postgres>,
    user_id: i64,
) -> Result<Vec<UserSessionItem>, String> {
    sqlx::query_as::<_, UserSessionItem>(
        "SELECT id::TEXT AS id,
                device_info,
                ip_address::TEXT AS ip_address,
                expires_at::TEXT AS expires_at,
                last_used_at::TEXT AS last_used_at,
                revoked_at::TEXT AS revoked_at,
                created_at::TEXT AS created_at
         FROM auth_schema.user_sessions
         WHERE user_id = $1
         ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn revoke_user_session(
    pool: &Pool<Postgres>,
    user_id: i64,
    session_id: Uuid,
) -> Result<(), String> {
    let res = sqlx::query(
        "UPDATE auth_schema.user_sessions
         SET revoked_at = NOW()
         WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL",
    )
    .bind(session_id)
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(db_err)?;

    if res.rows_affected() == 0 {
        return Err("Active session not found".to_string());
    }

    let _ = record_audit_log(
        pool,
        Some(user_id),
        "SESSION_REVOKED",
        None,
        None,
        json!({ "session_id": session_id.to_string() }),
    )
    .await;

    Ok(())
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ResendVerificationRequest {
    pub identifier: String,
    pub channel: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ResendVerificationResponse {
    pub verification_token: String,
    pub channel: String,
    pub expires_at: String,
}

#[derive(sqlx::FromRow)]
struct VerifyUserRow {
    id: i64,
    username: String,
    email: Option<String>,
    phone: Option<String>,
    is_verified: bool,
}

pub async fn resend_verification_token(
    pool: &Pool<Postgres>,
    req: &ResendVerificationRequest,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<ResendVerificationResponse, String> {
    let user = sqlx::query_as::<_, VerifyUserRow>(
        "SELECT id, username, email, phone, is_verified
         FROM auth_schema.users
         WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
           AND deleted_at IS NULL AND is_active = TRUE",
    )
    .bind(&req.identifier)
    .fetch_optional(pool)
    .await
    .map_err(db_err)?
    .ok_or_else(|| crate::tr!("auth.user_not_found"))?;

    if user.is_verified {
        return Err("Account is already verified".to_string());
    }

    let verification_token = Uuid::new_v4().simple().to_string();
    let channel = req
        .channel
        .as_deref()
        .unwrap_or_else(|| {
            if user.email.is_some() {
                "EMAIL"
            } else {
                "WHATSAPP"
            }
        })
        .to_string();
    let target = user
        .email
        .clone()
        .or_else(|| user.phone.clone())
        .unwrap_or_else(|| user.username.clone());
    let expires_at = Utc::now() + Duration::from_secs(24 * 60 * 60);

    sqlx::query(
        "INSERT INTO auth_schema.verification_tokens (user_id, token_hash, channel, target, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user.id)
    .bind(&verification_token)
    .bind(&channel)
    .bind(&target)
    .bind(expires_at)
    .execute(pool)
    .await
    .map_err(db_err)?;

    let _ = record_audit_log(
        pool,
        Some(user.id),
        "VERIFICATION_RESENT",
        ip_address,
        user_agent,
        json!({ "channel": channel }),
    )
    .await;

    Ok(ResendVerificationResponse {
        verification_token,
        channel,
        expires_at: expires_at.to_rfc3339(),
    })
}

// ============================================================================
// 3. ADMIN IAM (USERS, ROLES, PERMISSIONS, AUDIT LOGS)
// ============================================================================

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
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

pub async fn list_users(
    pool: &Pool<Postgres>,
    search: Option<&str>,
    is_active: Option<bool>,
) -> Result<Vec<AdminUserItem>, String> {
    sqlx::query_as::<_, AdminUserItem>(
        "SELECT id, username, full_name, email, phone, is_active, is_verified,
                failed_login_attempts,
                locked_until::TEXT AS locked_until,
                last_login_at::TEXT AS last_login_at,
                created_at::TEXT AS created_at
         FROM auth_schema.users
         WHERE deleted_at IS NULL
           AND ($1::TEXT IS NULL OR LOWER(username) LIKE '%' || LOWER($1) || '%' OR LOWER(full_name) LIKE '%' || LOWER($1) || '%' OR LOWER(COALESCE(email, '')) LIKE '%' || LOWER($1) || '%')
           AND ($2::BOOLEAN IS NULL OR is_active = $2)
         ORDER BY id DESC",
    )
    .bind(search)
    .bind(is_active)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateUserStatusRequest {
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
    pub unlock: Option<bool>,
}

pub async fn update_user_status(
    pool: &Pool<Postgres>,
    user_id: i64,
    req: &UpdateUserStatusRequest,
    actor_user_id: i64,
) -> Result<AdminUserItem, String> {
    let unlock = req.unlock.unwrap_or(false);
    let item = sqlx::query_as::<_, AdminUserItem>(
        "UPDATE auth_schema.users
         SET is_active = COALESCE($2, is_active),
             is_verified = COALESCE($3, is_verified),
             failed_login_attempts = CASE WHEN $4 THEN 0 ELSE failed_login_attempts END,
             locked_until = CASE WHEN $4 THEN NULL ELSE locked_until END,
             updated_by = $5,
             updated_at = NOW()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, username, full_name, email, phone, is_active, is_verified,
                   failed_login_attempts,
                   locked_until::TEXT AS locked_until,
                   last_login_at::TEXT AS last_login_at,
                   created_at::TEXT AS created_at",
    )
    .bind(user_id)
    .bind(req.is_active)
    .bind(req.is_verified)
    .bind(unlock)
    .bind(actor_user_id)
    .fetch_optional(pool)
    .await
    .map_err(db_err)?
    .ok_or_else(|| crate::tr!("auth.user_not_found"))?;

    let _ = record_audit_log(
        pool,
        Some(user_id),
        "USER_STATUS_UPDATED",
        None,
        None,
        json!({ "actor_user_id": actor_user_id, "is_active": req.is_active, "is_verified": req.is_verified, "unlock": unlock }),
    )
    .await;

    Ok(item)
}

pub async fn soft_delete_user(
    pool: &Pool<Postgres>,
    user_id: i64,
    actor_user_id: i64,
) -> Result<(), String> {
    let res = sqlx::query(
        "UPDATE auth_schema.users
         SET deleted_at = NOW(), is_active = FALSE, updated_by = $2, updated_at = NOW()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .bind(actor_user_id)
    .execute(pool)
    .await
    .map_err(db_err)?;

    if res.rows_affected() == 0 {
        return Err(crate::tr!("auth.user_not_found"));
    }

    let _ = logout_user(pool, user_id).await;
    let _ = record_audit_log(
        pool,
        Some(user_id),
        "USER_SOFT_DELETED",
        None,
        None,
        json!({ "actor_user_id": actor_user_id }),
    )
    .await;

    Ok(())
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct RoleItem {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct PermissionItem {
    pub id: i16,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

pub async fn list_roles(pool: &Pool<Postgres>) -> Result<Vec<RoleItem>, String> {
    sqlx::query_as::<_, RoleItem>(
        "SELECT id, code, name, description FROM auth_schema.roles ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn list_permissions(pool: &Pool<Postgres>) -> Result<Vec<PermissionItem>, String> {
    sqlx::query_as::<_, PermissionItem>(
        "SELECT id, code, name, description FROM auth_schema.permissions ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AssignRolePermissionsRequest {
    pub permission_codes: Vec<String>,
}

pub async fn assign_role_permissions(
    pool: &Pool<Postgres>,
    role_id: i16,
    req: &AssignRolePermissionsRequest,
) -> Result<(), String> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM auth_schema.roles WHERE id = $1)",
    )
    .bind(role_id)
    .fetch_one(pool)
    .await
    .map_err(db_err)?;
    if !exists {
        return Err("Role not found".to_string());
    }

    let mut tx = pool.begin().await.map_err(db_err)?;
    sqlx::query("DELETE FROM auth_schema.role_permissions WHERE role_id = $1")
        .bind(role_id)
        .execute(&mut *tx)
        .await
        .map_err(db_err)?;

    if !req.permission_codes.is_empty() {
        sqlx::query(
            "INSERT INTO auth_schema.role_permissions (role_id, permission_id)
             SELECT $1, p.id FROM auth_schema.permissions p WHERE p.code = ANY($2)
             ON CONFLICT (role_id, permission_id) DO NOTHING",
        )
        .bind(role_id)
        .bind(&req.permission_codes)
        .execute(&mut *tx)
        .await
        .map_err(db_err)?;
    }

    tx.commit().await.map_err(db_err)?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct AuditLogItem {
    pub id: i64,
    pub user_id: Option<i64>,
    pub event_type: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: String,
}

pub async fn list_audit_logs(
    pool: &Pool<Postgres>,
    user_id: Option<i64>,
    event_type: Option<&str>,
    limit: Option<i64>,
) -> Result<Vec<AuditLogItem>, String> {
    let lim = limit.unwrap_or(50).clamp(1, 200);
    sqlx::query_as::<_, AuditLogItem>(
        "SELECT id, user_id, event_type, ip_address::TEXT AS ip_address, user_agent,
                metadata, created_at::TEXT AS created_at
         FROM auth_schema.auth_audit_logs
         WHERE ($1::BIGINT IS NULL OR user_id = $1)
           AND ($2::TEXT IS NULL OR event_type = $2)
         ORDER BY id DESC
         LIMIT $3",
    )
    .bind(user_id)
    .bind(event_type)
    .bind(lim)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}
