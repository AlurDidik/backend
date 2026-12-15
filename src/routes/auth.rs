use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

use crate::auth::{
    assign_role, change_password, confirm_password_reset, get_user_permissions, login, logout_user,
    refresh_session, register_user, request_password_reset, verify_account, LoginRequest,
    LoginResponse, PasswordResetTokenResponse, RegisterRequest, RegisterResponse,
};
use crate::routes::{internal_or_bad_request, ErrorResponse, MessageResponse};

#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyAccountRequest {
    pub token: String,
    pub ip_address: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RefreshSessionRequest {
    pub refresh_token: String,
    pub ip_address: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LogoutRequest {
    pub user_id: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    pub user_id: i64,
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasswordResetRequestBody {
    pub identifier: String,
    pub channel: String,
    pub ip_address: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasswordResetConfirmBody {
    pub token: String,
    pub new_password: String,
    pub ip_address: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignRoleRequest {
    pub user_id: i64,
    pub role_code: String,
    pub assigned_by: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserPermissionsResponse {
    pub user_id: i64,
    pub permissions: Vec<String>,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        register_handler,
        verify_handler,
        login_handler,
        refresh_handler,
        logout_handler,
        change_password_handler,
        password_reset_request_handler,
        password_reset_confirm_handler,
        assign_role_handler,
        get_user_permissions_handler,
    ),
    components(schemas(
        RegisterRequest,
        RegisterResponse,
        VerifyAccountRequest,
        LoginRequest,
        LoginResponse,
        RefreshSessionRequest,
        LogoutRequest,
        ChangePasswordRequest,
        PasswordResetRequestBody,
        PasswordResetTokenResponse,
        PasswordResetConfirmBody,
        AssignRoleRequest,
        UserPermissionsResponse,
        MessageResponse,
        ErrorResponse,
    )),
    tags(
        (name = "Auth", description = "Identity & Access Management (IAM), RBAC, verification, session, and password endpoints")
    ),
    info(
        title = "AlurDidik Auth API",
        version = "1.0.0",
        description = "Authentication, RBAC, verification, session management, and password services for auth_schema"
    )
)]
pub struct AuthApiDoc;

pub fn auth_router(pool: Pool<Postgres>) -> Router {
    Router::new()
        .route("/register", post(register_handler))
        .route("/verify", post(verify_handler))
        .route("/login", post(login_handler))
        .route("/refresh", post(refresh_handler))
        .route("/logout", post(logout_handler))
        .route("/change-password", post(change_password_handler))
        .route("/password-reset/request", post(password_reset_request_handler))
        .route("/password-reset/confirm", post(password_reset_confirm_handler))
        .route("/roles/assign", post(assign_role_handler))
        .route("/users/{id}/permissions", get(get_user_permissions_handler))
        .with_state(pool)
}

pub fn auth_swagger() -> SwaggerUi {
    SwaggerUi::new("/api/v1/auth/docs")
        .url("/api/v1/auth/openapi.json", AuthApiDoc::openapi())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered and verification token issued", body = RegisterResponse),
        (status = 400, description = "Registration failed", body = ErrorResponse)
    )
)]
async fn register_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<RegisterRequest>,
) -> impl IntoResponse {
    match register_user(&pool, &payload, None).await {
        Ok(res) => (StatusCode::CREATED, Json(res)).into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/verify",
    tag = "Auth",
    request_body = VerifyAccountRequest,
    responses(
        (status = 200, description = "Account verified", body = MessageResponse),
        (status = 400, description = "Invalid or expired verification token", body = ErrorResponse)
    )
)]
async fn verify_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<VerifyAccountRequest>,
) -> impl IntoResponse {
    match verify_account(&pool, &payload.token, payload.ip_address.as_deref()).await {
        Ok(()) => (
            StatusCode::OK,
            Json(MessageResponse {
                message: "Account verified successfully".to_string(),
            }),
        )
            .into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse),
        (status = 403, description = "Account disabled, locked, or not verified", body = ErrorResponse),
        (status = 404, description = "User not found", body = ErrorResponse)
    )
)]
async fn login_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    match login(&pool, &payload.identifier, &payload.password, &payload.ip_address).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Auth",
    request_body = RefreshSessionRequest,
    responses(
        (status = 200, description = "Session refreshed", body = LoginResponse),
        (status = 401, description = "Invalid or expired refresh token", body = ErrorResponse)
    )
)]
async fn refresh_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<RefreshSessionRequest>,
) -> impl IntoResponse {
    match refresh_session(&pool, &payload.refresh_token, &payload.ip_address).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    request_body = LogoutRequest,
    responses(
        (status = 200, description = "All active sessions revoked", body = MessageResponse),
        (status = 400, description = "Logout failed", body = ErrorResponse)
    )
)]
async fn logout_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<LogoutRequest>,
) -> impl IntoResponse {
    match logout_user(&pool, payload.user_id).await {
        Ok(()) => (
            StatusCode::OK,
            Json(MessageResponse {
                message: "Logged out successfully".to_string(),
            }),
        )
            .into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/change-password",
    tag = "Auth",
    request_body = ChangePasswordRequest,
    responses(
        (status = 200, description = "Password updated", body = MessageResponse),
        (status = 401, description = "Current password is incorrect", body = ErrorResponse),
        (status = 404, description = "User not found", body = ErrorResponse)
    )
)]
async fn change_password_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<ChangePasswordRequest>,
) -> impl IntoResponse {
    match change_password(
        &pool,
        payload.user_id,
        &payload.current_password,
        &payload.new_password,
    )
    .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(MessageResponse {
                message: "Password changed successfully".to_string(),
            }),
        )
            .into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password-reset/request",
    tag = "Auth",
    request_body = PasswordResetRequestBody,
    responses(
        (status = 200, description = "Password reset token issued", body = PasswordResetTokenResponse),
        (status = 404, description = "User not found", body = ErrorResponse)
    )
)]
async fn password_reset_request_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<PasswordResetRequestBody>,
) -> impl IntoResponse {
    match request_password_reset(&pool, &payload.identifier, &payload.channel, &payload.ip_address)
        .await
    {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password-reset/confirm",
    tag = "Auth",
    request_body = PasswordResetConfirmBody,
    responses(
        (status = 200, description = "Password reset completed", body = MessageResponse),
        (status = 400, description = "Invalid or expired reset token", body = ErrorResponse)
    )
)]
async fn password_reset_confirm_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<PasswordResetConfirmBody>,
) -> impl IntoResponse {
    match confirm_password_reset(
        &pool,
        &payload.token,
        &payload.new_password,
        &payload.ip_address,
    )
    .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(MessageResponse {
                message: "Password reset completed successfully".to_string(),
            }),
        )
            .into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/roles/assign",
    tag = "Auth",
    request_body = AssignRoleRequest,
    responses(
        (status = 200, description = "Role assigned to user", body = MessageResponse),
        (status = 404, description = "Role not found", body = ErrorResponse)
    )
)]
async fn assign_role_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<AssignRoleRequest>,
) -> impl IntoResponse {
    match assign_role(&pool, payload.user_id, &payload.role_code, payload.assigned_by).await {
        Ok(()) => (
            StatusCode::OK,
            Json(MessageResponse {
                message: "Role assigned successfully".to_string(),
            }),
        )
            .into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/users/{id}/permissions",
    tag = "Auth",
    params(
        ("id" = i64, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User permissions", body = UserPermissionsResponse),
        (status = 400, description = "Query failed", body = ErrorResponse)
    )
)]
async fn get_user_permissions_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match get_user_permissions(&pool, id).await {
        Ok(permissions) => (
            StatusCode::OK,
            Json(UserPermissionsResponse {
                user_id: id,
                permissions,
            }),
        )
            .into_response(),
        Err(err) => internal_or_bad_request(err).into_response(),
    }
}
