use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub struct UserRow {
    pub id: i64,
    pub username: String,
    #[allow(dead_code)]
    pub email: Option<String>,
    pub password_hash: String,
    pub full_name: String,
    pub is_active: bool,
    pub is_verified: bool,
    pub failed_login_attempts: i16,
    pub locked_until: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
pub struct IdUsernameRow {
    pub id: i64,
    pub username: String,
}

#[derive(sqlx::FromRow)]
pub struct SmallIdRow {
    pub id: i16,
}

#[derive(sqlx::FromRow)]
pub struct CodeRow {
    pub code: String,
}

#[derive(sqlx::FromRow)]
pub struct PasswordHashRow {
    pub password_hash: String,
}

#[derive(sqlx::FromRow)]
pub struct VerificationTokenRow {
    pub id: i64,
    pub user_id: i64,
    pub expires_at: DateTime<Utc>,
    pub verified_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
pub struct ResetTokenRow {
    pub id: i64,
    pub user_id: i64,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
pub struct SessionRow {
    pub id: Uuid,
    pub user_id: i64,
    #[allow(dead_code)]
    pub refresh_token_hash: String,
    pub revoked_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
    pub replaced_by_session_id: Option<Uuid>,
    pub remember_me: bool,
}

#[derive(sqlx::FromRow)]
pub struct MenuRow {
    pub code: String,
    pub label: String,
    pub path: String,
    pub icon: String,
    pub group: String,
    #[allow(dead_code)]
    pub sort_order: i16,
    #[allow(dead_code)]
    pub id: i16,
}

#[derive(sqlx::FromRow)]
pub struct MeRow {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub must_change_password: bool,
}

#[derive(sqlx::FromRow)]
pub struct VerifyUserRow {
    pub id: i64,
    pub username: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_verified: bool,
}
