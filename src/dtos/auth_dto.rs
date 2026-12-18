use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

pub use crate::auth::{
    AssignRoleMenusRequest, LoginRequest, LoginResponse, MenuItem, PasswordResetTokenResponse,
    RegisterRequest, RegisterResponse, UpsertMenuRequest, UserMenusResponse,
};
pub use crate::auth_ops::{
    AdminUserItem, AssignRolePermissionsRequest, AuditLogItem, MeResponse, PermissionItem,
    ResendVerificationRequest, ResendVerificationResponse, RoleItem, UpdateUserStatusRequest,
    UserSessionItem,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyAccountRequest {
    pub token: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RefreshSessionRequest {
    pub refresh_token: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LogoutRequest {
    #[allow(dead_code)]
    pub user_id: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    #[allow(dead_code)]
    pub user_id: Option<i64>,
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasswordResetRequestBody {
    pub identifier: String,
    pub channel: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasswordResetConfirmBody {
    pub token: String,
    pub new_password: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignRoleRequest {
    pub user_id: i64,
    pub role_code: String,
    pub assigned_by: Option<i64>,
}

#[derive(Debug, serde::Serialize, ToSchema)]
pub struct UserPermissionsResponse {
    pub user_id: i64,
    pub permissions: Vec<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct UserListQuery {
    pub search: Option<String>,
    pub is_active: Option<bool>,
    #[param(minimum = 1)]
    pub page: Option<u32>,
    #[param(minimum = 1, maximum = 100)]
    pub per_page: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SessionListQuery {
    #[param(minimum = 1)]
    pub page: Option<u32>,
    #[param(minimum = 1, maximum = 100)]
    pub per_page: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AuditLogQuery {
    pub user_id: Option<i64>,
    pub event_type: Option<String>,
    #[param(minimum = 1)]
    pub page: Option<u32>,
    #[param(minimum = 1, maximum = 100)]
    pub per_page: Option<u32>,
    /// Legacy alias for `per_page` when `per_page` is omitted.
    #[param(minimum = 1, maximum = 100)]
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct RoleListQuery {
    pub search: Option<String>,
    #[param(minimum = 1)]
    pub page: Option<u32>,
    #[param(minimum = 1, maximum = 100)]
    pub per_page: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PermissionListQuery {
    pub search: Option<String>,
    #[param(minimum = 1)]
    pub page: Option<u32>,
    #[param(minimum = 1, maximum = 100)]
    pub per_page: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct MenuListQuery {
    /// Return nested tree (children[]) when true. Default: false (flat list).
    pub tree: Option<bool>,
}
