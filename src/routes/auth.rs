use axum::{
    body::{to_bytes, Body},
    extract::{Path, State},
    http::{header, HeaderMap, Request, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Pool, Postgres};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

use crate::auth::{
    assign_role, assign_role_menus, change_password, confirm_password_reset, get_menus_for_roles_db,
    get_user_menus, get_user_permissions, login, logout_user, refresh_session, register_user,
    request_password_reset, upsert_menu, verify_access_token, verify_account,
    AssignRoleMenusRequest, JwtClaims, LoginRequest, LoginResponse, MenuItem,
    PasswordResetTokenResponse, RegisterRequest, RegisterResponse, UpsertMenuRequest,
    UserMenusResponse,
};
use crate::errors::{AppError, AppErrorSchema};
use crate::routes::{ErrorResponse, MessageResponse};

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
        get_my_menus_handler,
        get_user_menus_handler,
        upsert_menu_handler,
        assign_role_menus_handler,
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
        MenuItem,
        UserMenusResponse,
        UpsertMenuRequest,
        AssignRoleMenusRequest,
        MessageResponse,
        ErrorResponse,
        AppErrorSchema,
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
    let password_validated = Router::new()
        .route("/register", post(register_handler))
        .route("/login", post(login_handler))
        .route("/change-password", post(change_password_handler))
        .route("/password-reset/confirm", post(password_reset_confirm_handler))
        .route_layer(middleware::from_fn(password_validation_middleware));

    let public = Router::new()
        .route("/verify", post(verify_handler))
        .route("/refresh", post(refresh_handler))
        .route("/logout", post(logout_handler))
        .route("/password-reset/request", post(password_reset_request_handler))
        .route("/roles/assign", post(assign_role_handler))
        .route("/menus", get(get_my_menus_handler).post(upsert_menu_handler))
        .route("/roles/menus", post(assign_role_menus_handler))
        .route("/users/{id}/menus", get(get_user_menus_handler))
        .route("/users/{id}/permissions", get(get_user_permissions_handler));

    password_validated.merge(public).with_state(pool)
}

pub fn auth_swagger() -> SwaggerUi {
    SwaggerUi::new("/api/v1/auth/docs")
        .url("/api/v1/auth/openapi.json", AuthApiDoc::openapi())
}

fn validate_password_strength(password: &str, field_name: &str) -> Result<(), AppError> {
    let mut issues = Vec::new();
    if password.len() < 8 {
        issues.push(crate::tr!("validation.password_min_length"));
    }
    if password.len() > 128 {
        issues.push(crate::tr!("validation.password_max_length"));
    }
    let has_letter = password.chars().any(|c| c.is_ascii_alphabetic());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    if !has_letter || !has_digit {
        issues.push(crate::tr!("validation.password_letter_digit"));
    }
    if issues.is_empty() {
        return Ok(());
    }

    Err(AppError::validation_with_details(
        crate::tr!("validation.invalid_password"),
        issues
            .into_iter()
            .map(|issue| crate::routes::ErrorDetail {
                field: field_name.to_string(),
                issue: issue.to_string(),
            })
            .collect(),
    ))
}

/// Validates password fields before auth handler execution for selected routes.
/// Applied only to routes that accept password-bearing payloads.
async fn password_validation_middleware(
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let path = req.uri().path().to_string();
    let (parts, body) = req.into_parts();
    let bytes = to_bytes(body, 1024 * 64)
        .await
        .map_err(|_| AppError::bad_request("validation.invalid_or_large_body"))?;

    if !bytes.is_empty() {
        let value: Value = serde_json::from_slice(&bytes)
            .map_err(|_| AppError::bad_request("validation.invalid_json"))?;

        match path.as_str() {
            "/register" | "/login" => {
                if let Some(password) = value.get("password").and_then(Value::as_str) {
                    validate_password_strength(password, "password")?;
                } else {
                    return Err(AppError::bad_request(crate::tr!("validation.missing_field", field = "password")));
                }
            }
            "/change-password" => {
                let current = value
                    .get("current_password")
                    .and_then(Value::as_str)
                    .ok_or_else(|| AppError::bad_request(crate::tr!("validation.missing_field", field = "current_password")))?;
                let new_password = value
                    .get("new_password")
                    .and_then(Value::as_str)
                    .ok_or_else(|| AppError::bad_request(crate::tr!("validation.missing_field", field = "new_password")))?;
                validate_password_strength(current, "current_password")?;
                validate_password_strength(new_password, "new_password")?;
                if current == new_password {
                    return Err(AppError::validation_with_details(
                        crate::tr!("validation.invalid_password"),
                        vec![crate::routes::ErrorDetail {
                            field: "new_password".to_string(),
                            issue: crate::tr!("validation.password_must_differ"),
                        }],
                    ));
                }
            }
            "/password-reset/confirm" => {
                if let Some(new_password) = value.get("new_password").and_then(Value::as_str) {
                    validate_password_strength(new_password, "new_password")?;
                } else {
                    return Err(AppError::bad_request(crate::tr!("validation.missing_field", field = "new_password")));
                }
            }
            _ => {}
        }
    }

    let req = Request::from_parts(parts, Body::from(bytes));
    Ok(next.run(req).await)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered and verification token issued", body = RegisterResponse),
        (status = 400, description = "Registration failed", body = ErrorResponse),
        (status = 422, description = "Validation failed", body = AppErrorSchema),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn register_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = register_user(&pool, &payload, None).await?;
    Ok((StatusCode::CREATED, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/verify",
    tag = "Auth",
    request_body = VerifyAccountRequest,
    responses(
        (status = 200, description = "Account verified", body = MessageResponse),
        (status = 400, description = "Invalid or expired verification token", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn verify_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<VerifyAccountRequest>,
) -> Result<impl IntoResponse, AppError> {
    verify_account(&pool, &payload.token, payload.ip_address.as_deref()).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: crate::tr!("auth.account_verified_success"),
        }),
    )
        .into_response())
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
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 422, description = "Validation failed", body = AppErrorSchema),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn login_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = login(&pool, &payload.identifier, &payload.password, &payload.ip_address).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Auth",
    request_body = RefreshSessionRequest,
    responses(
        (status = 200, description = "Session refreshed", body = LoginResponse),
        (status = 401, description = "Invalid or expired refresh token", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn refresh_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<RefreshSessionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = refresh_session(&pool, &payload.refresh_token, &payload.ip_address).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    request_body = LogoutRequest,
    responses(
        (status = 200, description = "All active sessions revoked", body = MessageResponse),
        (status = 400, description = "Logout failed", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn logout_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<LogoutRequest>,
) -> Result<impl IntoResponse, AppError> {
    match logout_user(&pool, payload.user_id).await {
        Ok(()) => {
            Ok((
                StatusCode::OK,
                Json(MessageResponse {
                    message: crate::tr!("auth.logged_out_success"),
                }),
            )
                .into_response())
        }
        Err(err) => Err(AppError::bad_request(err)),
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
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 422, description = "Validation failed", body = AppErrorSchema),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn change_password_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    match change_password(
        &pool,
        payload.user_id,
        &payload.current_password,
        &payload.new_password,
    )
    .await
    {
        Ok(()) => {
            Ok((
                StatusCode::OK,
                Json(MessageResponse {
                    message: crate::tr!("auth.password_changed_success"),
                }),
            )
                .into_response())
        }
        Err(err) => Err(AppError::bad_request(err)),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password-reset/request",
    tag = "Auth",
    request_body = PasswordResetRequestBody,
    responses(
        (status = 200, description = "Password reset token issued", body = PasswordResetTokenResponse),
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn password_reset_request_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<PasswordResetRequestBody>,
) -> Result<impl IntoResponse, AppError> {
    let res = request_password_reset(&pool, &payload.identifier, &payload.channel, &payload.ip_address).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password-reset/confirm",
    tag = "Auth",
    request_body = PasswordResetConfirmBody,
    responses(
        (status = 200, description = "Password reset completed", body = MessageResponse),
        (status = 400, description = "Invalid or expired reset token", body = ErrorResponse),
        (status = 422, description = "Validation failed", body = AppErrorSchema),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn password_reset_confirm_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<PasswordResetConfirmBody>,
) -> Result<impl IntoResponse, AppError> {
    match confirm_password_reset(
        &pool,
        &payload.token,
        &payload.new_password,
        &payload.ip_address,
    )
    .await
    {
        Ok(()) => {
            Ok((
                StatusCode::OK,
                Json(MessageResponse {
                    message: crate::tr!("auth.password_reset_success"),
                }),
            )
                .into_response())
        }
        Err(err) => Err(AppError::bad_request(err)),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/roles/assign",
    tag = "Auth",
    request_body = AssignRoleRequest,
    responses(
        (status = 200, description = "Role assigned to user", body = MessageResponse),
        (status = 404, description = "Role not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn assign_role_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<AssignRoleRequest>,
) -> Result<impl IntoResponse, AppError> {
    match assign_role(&pool, payload.user_id, &payload.role_code, payload.assigned_by).await {
        Ok(()) => {
            Ok((
                StatusCode::OK,
                Json(MessageResponse {
                    message: crate::tr!("auth.role_assigned_success"),
                }),
            )
                .into_response())
        }
        Err(err) => Err(AppError::bad_request(err)),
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
        (status = 400, description = "Query failed", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn get_user_permissions_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let permissions = get_user_permissions(&pool, id).await?;
    Ok((
        StatusCode::OK,
        Json(UserPermissionsResponse {
            user_id: id,
            permissions,
        }),
    ).into_response())
}

fn extract_bearer_claims(headers: &HeaderMap) -> Result<JwtClaims, AppError> {
    let auth_header = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let token = auth_header
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::unauthorized("Missing or invalid Authorization Bearer token"))?;

    verify_access_token(token).map_err(AppError::unauthorized)
}

fn require_admin(headers: &HeaderMap) -> Result<JwtClaims, AppError> {
    let claims = extract_bearer_claims(headers)?;
    if !claims.roles.iter().any(|r| r == "ADMIN") {
        return Err(AppError::forbidden("Admin role is required to maintain menus"));
    }
    Ok(claims)
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/menus",
    tag = "Auth",
    responses(
        (status = 200, description = "Accessible menus from JWT Bearer token", body = UserMenusResponse),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema)
    )
)]
async fn get_my_menus_handler(
    State(pool): State<Pool<Postgres>>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let claims = extract_bearer_claims(&headers)?;
    let menus = get_menus_for_roles_db(&pool, &claims.roles).await?;
    Ok((
        StatusCode::OK,
        Json(UserMenusResponse {
            user_id: claims.sub,
            role_codes: claims.roles,
            menus,
        }),
    )
        .into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/menus",
    tag = "Auth",
    request_body = UpsertMenuRequest,
    responses(
        (status = 200, description = "Menu created or updated (Admin only)", body = MenuItem),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema)
    )
)]
async fn upsert_menu_handler(
    State(pool): State<Pool<Postgres>>,
    headers: HeaderMap,
    Json(payload): Json<UpsertMenuRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&headers)?;
    let res = upsert_menu(&pool, &payload).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/roles/menus",
    tag = "Auth",
    request_body = AssignRoleMenusRequest,
    responses(
        (status = 200, description = "Menus assigned to role (Admin only)", body = MessageResponse),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema),
        (status = 404, description = "Role not found", body = ErrorResponse)
    )
)]
async fn assign_role_menus_handler(
    State(pool): State<Pool<Postgres>>,
    headers: HeaderMap,
    Json(payload): Json<AssignRoleMenusRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&headers)?;
    assign_role_menus(&pool, &payload).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Role menus updated successfully".to_string(),
        }),
    )
        .into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/users/{id}/menus",
    tag = "Auth",
    params(
        ("id" = i64, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "Accessible menus for user", body = UserMenusResponse),
        (status = 400, description = "Query failed", body = ErrorResponse)
    )
)]
async fn get_user_menus_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let res = get_user_menus(&pool, id).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}
