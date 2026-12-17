use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{Extension, Path, Query, State},
    http::{HeaderMap, Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Pool, Postgres};
use utoipa::{IntoParams, OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;
use uuid::Uuid;

use crate::auth::{
    AssignRoleMenusRequest, JwtClaims, LoginRequest, LoginResponse, MenuItem,
    PasswordResetTokenResponse, RegisterRequest, RegisterResponse, UpdateMenuRequest,
    UpsertMenuRequest, UserMenusResponse, assign_role, assign_role_menus, change_password,
    confirm_password_reset, delete_menu, get_menu_by_id, get_menus_for_roles_db,
    get_user_permissions, list_menu_tree, list_menus, login, logout_user, refresh_session,
    register_user, request_password_reset, update_menu, upsert_menu, verify_access_token,
    verify_account,
};
use crate::auth_ops::{
    AdminUserItem, AssignRolePermissionsRequest, AuditLogItem, MeResponse, PaginatedUsersResponse,
    PermissionItem, ResendVerificationRequest, ResendVerificationResponse, RoleItem,
    UpdateUserStatusRequest, UserSessionItem, assign_role_permissions, get_me, list_audit_logs,
    list_permissions, list_roles, list_user_sessions, list_users, resend_verification_token,
    revoke_user_session, soft_delete_user, update_user_status,
};
use crate::errors::{AppError, AppErrorSchema};
use crate::routes::{ErrorResponse, MessageResponse};
use crate::utils::pagination::{PaginationLinks, paginated_json_response};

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
        resend_verification_handler,
        login_handler,
        refresh_handler,
        logout_handler,
        change_password_handler,
        password_reset_request_handler,
        password_reset_confirm_handler,
        me_handler,
        list_sessions_handler,
        revoke_session_handler,
        assign_role_handler,
        get_user_permissions_handler,
        get_my_menus_handler,
        list_menus_handler,
        list_menu_tree_handler,
        get_menu_by_id_handler,
        upsert_menu_handler,
        update_menu_handler,
        delete_menu_handler,
        assign_role_menus_handler,
        list_users_handler,
        update_user_status_handler,
        soft_delete_user_handler,
        list_roles_handler,
        list_permissions_handler,
        assign_role_permissions_handler,
        list_audit_logs_handler,
    ),
    components(schemas(
        RegisterRequest,
        RegisterResponse,
        VerifyAccountRequest,
        ResendVerificationRequest,
        ResendVerificationResponse,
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
        MeResponse,
        UserSessionItem,
        AdminUserItem,
        PaginatedUsersResponse,
        PaginationLinks,
        UpdateUserStatusRequest,
        RoleItem,
        PermissionItem,
        AssignRolePermissionsRequest,
        AuditLogItem,
        MenuItem,
        UserMenusResponse,
        UpsertMenuRequest,
        UpdateMenuRequest,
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
    let public_password_validated = Router::new()
        .route("/register", post(register_handler))
        .route("/login", post(login_handler))
        .route(
            "/password-reset/confirm",
            post(password_reset_confirm_handler),
        )
        .route_layer(middleware::from_fn(password_validation_middleware));

    let public = Router::new()
        .route("/verify", post(verify_handler))
        .route("/verify/resend", post(resend_verification_handler))
        .route("/refresh", post(refresh_handler))
        .route(
            "/password-reset/request",
            post(password_reset_request_handler),
        );

    let protected_password_validated = Router::new()
        .route("/change-password", post(change_password_handler))
        .route_layer(middleware::from_fn(password_validation_middleware));

    let protected = Router::new()
        .merge(protected_password_validated)
        .route("/me", get(me_handler))
        .route("/logout", post(logout_handler))
        .route("/sessions", get(list_sessions_handler))
        .route("/sessions/{id}", delete(revoke_session_handler))
        .route(
            "/menus",
            get(get_my_menus_handler).post(upsert_menu_handler),
        )
        .route("/menus/all", get(list_menus_handler))
        .route("/menus/tree", get(list_menu_tree_handler))
        .route(
            "/menus/{id}",
            get(get_menu_by_id_handler)
                .patch(update_menu_handler)
                .delete(delete_menu_handler),
        )
        .route("/roles/menus", post(assign_role_menus_handler))
        .route("/roles/assign", post(assign_role_handler))
        .route("/users", get(list_users_handler))
        .route("/users/{id}", delete(soft_delete_user_handler))
        .route("/users/{id}/status", patch(update_user_status_handler))
        .route("/users/{id}/permissions", get(get_user_permissions_handler))
        .route("/roles", get(list_roles_handler))
        .route("/permissions", get(list_permissions_handler))
        .route(
            "/roles/{id}/permissions",
            post(assign_role_permissions_handler),
        )
        .route("/audit-logs", get(list_audit_logs_handler))
        .route_layer(middleware::from_fn(jwt_auth_middleware));

    public_password_validated
        .merge(public)
        .merge(protected)
        .with_state(pool)
}

pub fn auth_swagger() -> SwaggerUi {
    SwaggerUi::new("/api/v1/auth/docs").url("/api/v1/auth/openapi.json", AuthApiDoc::openapi())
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

        // Match by suffix so this works both for nested routers and direct mounts.
        if path.ends_with("/register") || path.ends_with("/login") {
            if let Some(password) = value.get("password").and_then(Value::as_str) {
                validate_password_strength(password, "password")?;
            } else {
                return Err(AppError::bad_request(crate::tr!(
                    "validation.missing_field",
                    field = "password"
                )));
            }
        } else if path.ends_with("/change-password") {
            let current = value
                .get("current_password")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    AppError::bad_request(crate::tr!(
                        "validation.missing_field",
                        field = "current_password"
                    ))
                })?;
            let new_password = value
                .get("new_password")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    AppError::bad_request(crate::tr!(
                        "validation.missing_field",
                        field = "new_password"
                    ))
                })?;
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
        } else if path.ends_with("/password-reset/confirm") {
            if let Some(new_password) = value.get("new_password").and_then(Value::as_str) {
                validate_password_strength(new_password, "new_password")?;
            } else {
                return Err(AppError::bad_request(crate::tr!(
                    "validation.missing_field",
                    field = "new_password"
                )));
            }
        }
    }

    let req = Request::from_parts(parts, Body::from(bytes));
    Ok(next.run(req).await)
}

fn extract_client_context(
    headers: &HeaderMap,
    body_ip: Option<&str>,
    body_ua: Option<&str>,
) -> (Option<String>, Option<String>) {
    let header_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
        });

    let ip = header_ip
        .or_else(|| body_ip.map(str::trim).filter(|s| !s.is_empty()))
        .map(str::to_string);

    let ua = body_ua
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            headers
                .get(header::USER_AGENT)
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .map(str::to_string);

    (ip, ua)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth - Registration & Verification",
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
    headers: HeaderMap,
    Json(payload): Json<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (ip, ua) = extract_client_context(&headers, None, None);
    let res = register_user(&pool, &payload, ip.as_deref(), ua.as_deref()).await?;
    Ok((StatusCode::CREATED, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/verify",
    tag = "Auth - Registration & Verification",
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
    headers: HeaderMap,
    Json(payload): Json<VerifyAccountRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (ip, ua) = extract_client_context(
        &headers,
        payload.ip_address.as_deref(),
        payload.user_agent.as_deref(),
    );
    verify_account(&pool, &payload.token, ip.as_deref(), ua.as_deref()).await?;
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
    tag = "Auth - Session",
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
    headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (ip, ua) = extract_client_context(
        &headers,
        payload.ip_address.as_deref(),
        payload.user_agent.as_deref(),
    );
    let res = login(
        &pool,
        &payload.identifier,
        &payload.password,
        ip.as_deref(),
        ua.as_deref(),
    )
    .await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Auth - Session",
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
    headers: HeaderMap,
    Json(payload): Json<RefreshSessionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (ip, ua) = extract_client_context(
        &headers,
        payload.ip_address.as_deref(),
        payload.user_agent.as_deref(),
    );
    let res = refresh_session(&pool, &payload.refresh_token, ip.as_deref(), ua.as_deref()).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth - Session",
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
    Extension(claims): Extension<JwtClaims>,
    Json(_payload): Json<LogoutRequest>,
) -> Result<impl IntoResponse, AppError> {
    logout_user(&pool, claims.sub)
        .await
        .map_err(AppError::from)?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: crate::tr!("auth.logged_out_success"),
        }),
    )
        .into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/change-password",
    tag = "Auth - Password",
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
    Extension(claims): Extension<JwtClaims>,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    change_password(
        &pool,
        claims.sub,
        &payload.current_password,
        &payload.new_password,
    )
    .await
    .map_err(AppError::from)?;

    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: crate::tr!("auth.password_changed_success"),
        }),
    )
        .into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password-reset/request",
    tag = "Auth - Password",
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
    headers: HeaderMap,
    Json(payload): Json<PasswordResetRequestBody>,
) -> Result<impl IntoResponse, AppError> {
    let (ip, ua) = extract_client_context(
        &headers,
        payload.ip_address.as_deref(),
        payload.user_agent.as_deref(),
    );
    let res = request_password_reset(
        &pool,
        &payload.identifier,
        &payload.channel,
        ip.as_deref(),
        ua.as_deref(),
    )
    .await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password-reset/confirm",
    tag = "Auth - Password",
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
    headers: HeaderMap,
    Json(payload): Json<PasswordResetConfirmBody>,
) -> Result<impl IntoResponse, AppError> {
    let (ip, ua) = extract_client_context(
        &headers,
        payload.ip_address.as_deref(),
        payload.user_agent.as_deref(),
    );
    confirm_password_reset(
        &pool,
        &payload.token,
        &payload.new_password,
        ip.as_deref(),
        ua.as_deref(),
    )
    .await
    .map_err(AppError::from)?;

    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: crate::tr!("auth.password_reset_success"),
        }),
    )
        .into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/roles/assign",
    tag = "Auth - RBAC & Admin",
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
    Extension(claims): Extension<JwtClaims>,
    Json(payload): Json<AssignRoleRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let assigned_by = payload.assigned_by.or(Some(claims.sub));
    match assign_role(&pool, payload.user_id, &payload.role_code, assigned_by).await {
        Ok(()) => Ok((
            StatusCode::OK,
            Json(MessageResponse {
                message: crate::tr!("auth.role_assigned_success"),
            }),
        )
            .into_response()),
        Err(err) => Err(AppError::bad_request(err)),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/users/{id}/permissions",
    tag = "Auth - RBAC & Admin",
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
    )
        .into_response())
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

async fn jwt_auth_middleware(mut req: Request<Body>, next: Next) -> Result<Response, AppError> {
    let claims = extract_bearer_claims(req.headers())?;
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

fn require_admin_claims(claims: &JwtClaims) -> Result<(), AppError> {
    if !claims.roles.iter().any(|r| r == "ADMIN") {
        return Err(AppError::forbidden("Admin role is required"));
    }
    Ok(())
}

#[derive(Debug, Deserialize, IntoParams)]
struct MenuListQuery {
    /// Return nested tree (children[]) when true. Default: false (flat list).
    tree: Option<bool>,
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/menus",
    tag = "Auth - Menus",
    responses(
        (status = 200, description = "Accessible menus (tree with submenus) from JWT Bearer token", body = UserMenusResponse),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema)
    )
)]
async fn get_my_menus_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
) -> Result<impl IntoResponse, AppError> {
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
    get,
    path = "/api/v1/auth/menus/all",
    tag = "Auth - Menus",
    params(MenuListQuery),
    responses(
        (status = 200, description = "List all menus for maintenance (Admin only). Flat by default, tree when ?tree=true", body = Vec<MenuItem>),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema)
    )
)]
async fn list_menus_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Query(q): Query<MenuListQuery>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = if q.tree.unwrap_or(false) {
        list_menu_tree(&pool).await?
    } else {
        list_menus(&pool).await?
    };
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/menus/tree",
    tag = "Auth - Menus",
    responses(
        (status = 200, description = "List all menus as nested tree (Admin only)", body = Vec<MenuItem>),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema)
    )
)]
async fn list_menu_tree_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = list_menu_tree(&pool).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/menus/{id}",
    tag = "Auth - Menus",
    params(("id" = i16, Path, description = "Menu ID")),
    responses(
        (status = 200, description = "Get menu by ID (Admin only)", body = MenuItem),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema),
        (status = 404, description = "Menu not found", body = ErrorResponse)
    )
)]
async fn get_menu_by_id_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Path(id): Path<i16>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = get_menu_by_id(&pool, id).await.map_err(|e| {
        if e.contains("not found") {
            AppError::not_found(e)
        } else {
            AppError::bad_request(e)
        }
    })?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/menus",
    tag = "Auth - Menus",
    request_body = UpsertMenuRequest,
    responses(
        (status = 200, description = "Menu created or updated by code (Admin only). Supports parent_id for submenus.", body = MenuItem),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema)
    )
)]
async fn upsert_menu_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Json(payload): Json<UpsertMenuRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = upsert_menu(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    patch,
    path = "/api/v1/auth/menus/{id}",
    tag = "Auth - Menus",
    params(("id" = i16, Path, description = "Menu ID")),
    request_body = UpdateMenuRequest,
    responses(
        (status = 200, description = "Menu updated (Admin only)", body = MenuItem),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema),
        (status = 404, description = "Menu not found", body = ErrorResponse)
    )
)]
async fn update_menu_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Path(id): Path<i16>,
    Json(payload): Json<UpdateMenuRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = update_menu(&pool, id, &payload).await.map_err(|e| {
        if e.contains("not found") {
            AppError::not_found(e)
        } else {
            AppError::bad_request(e)
        }
    })?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    delete,
    path = "/api/v1/auth/menus/{id}",
    tag = "Auth - Menus",
    params(("id" = i16, Path, description = "Menu ID")),
    responses(
        (status = 200, description = "Menu deleted (Admin only). Child menus become root menus.", body = MessageResponse),
        (status = 401, description = "Missing or invalid Bearer token", body = AppErrorSchema),
        (status = 403, description = "Admin role required", body = AppErrorSchema),
        (status = 404, description = "Menu not found", body = ErrorResponse)
    )
)]
async fn delete_menu_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Path(id): Path<i16>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    delete_menu(&pool, id).await.map_err(|e| {
        if e.contains("not found") {
            AppError::not_found(e)
        } else {
            AppError::bad_request(e)
        }
    })?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Menu deleted successfully".to_string(),
        }),
    )
        .into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/roles/menus",
    tag = "Auth - Menus",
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
    Extension(claims): Extension<JwtClaims>,
    Json(payload): Json<AssignRoleMenusRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    assign_role_menus(&pool, &payload).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Role menus updated successfully".to_string(),
        }),
    )
        .into_response())
}

#[derive(Debug, Deserialize, IntoParams)]
struct UserListQuery {
    search: Option<String>,
    is_active: Option<bool>,
    #[param(minimum = 1)]
    page: Option<u32>,
    #[param(minimum = 1, maximum = 100)]
    per_page: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
struct AuditLogQuery {
    user_id: Option<i64>,
    event_type: Option<String>,
    limit: Option<i64>,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/verify/resend",
    tag = "Auth - Registration & Verification",
    request_body = ResendVerificationRequest,
    responses(
        (status = 200, description = "Verification token resent", body = ResendVerificationResponse),
        (status = 400, description = "Already verified or invalid request", body = ErrorResponse),
        (status = 404, description = "User not found", body = ErrorResponse)
    )
)]
async fn resend_verification_handler(
    State(pool): State<Pool<Postgres>>,
    headers: HeaderMap,
    Json(payload): Json<ResendVerificationRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (ip, ua) = extract_client_context(&headers, None, None);
    let res = resend_verification_token(&pool, &payload, ip.as_deref(), ua.as_deref()).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "Auth - Profile & Sessions",
    responses(
        (status = 200, description = "Current authenticated user profile", body = MeResponse),
        (status = 401, description = "Unauthorized", body = AppErrorSchema)
    )
)]
async fn me_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
) -> Result<impl IntoResponse, AppError> {
    let res = get_me(&pool, claims.sub).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/sessions",
    tag = "Auth - Profile & Sessions",
    responses(
        (status = 200, description = "User sessions", body = Vec<UserSessionItem>),
        (status = 401, description = "Unauthorized", body = AppErrorSchema)
    )
)]
async fn list_sessions_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_user_sessions(&pool, claims.sub).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    delete,
    path = "/api/v1/auth/sessions/{id}",
    tag = "Auth - Profile & Sessions",
    params(("id" = String, Path, description = "Session UUID")),
    responses(
        (status = 200, description = "Session revoked", body = MessageResponse),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 404, description = "Session not found", body = ErrorResponse)
    )
)]
async fn revoke_session_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let session_id =
        Uuid::parse_str(&id).map_err(|_| AppError::bad_request("Invalid session UUID"))?;
    revoke_user_session(&pool, claims.sub, session_id).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Session revoked".to_string(),
        }),
    )
        .into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/users",
    tag = "Auth - RBAC & Admin",
    params(UserListQuery),
    responses(
        (status = 200, description = "Paginated list of users (Admin only)", body = PaginatedUsersResponse),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 403, description = "Forbidden", body = AppErrorSchema)
    )
)]
async fn list_users_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    req_headers: axum::http::HeaderMap,
    Query(q): Query<UserListQuery>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = list_users(&pool, q.search.as_deref(), q.is_active, q.page, q.per_page).await?;

    let mut extra_params = Vec::new();
    if let Some(s) = q.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        extra_params.push(("search", s.to_string()));
    }
    if let Some(active) = q.is_active {
        extra_params.push(("is_active", active.to_string()));
    }

    Ok(paginated_json_response(
        &req_headers,
        "/api/v1/auth/users",
        &extra_params,
        &res,
    ))
}

#[utoipa::path(
    patch,
    path = "/api/v1/auth/users/{id}/status",
    tag = "Auth - RBAC & Admin",
    params(("id" = i64, Path, description = "User ID")),
    request_body = UpdateUserStatusRequest,
    responses(
        (status = 200, description = "User status updated (Admin only)", body = AdminUserItem),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 403, description = "Forbidden", body = AppErrorSchema),
        (status = 404, description = "User not found", body = ErrorResponse)
    )
)]
async fn update_user_status_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateUserStatusRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = update_user_status(&pool, id, &payload, claims.sub).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    delete,
    path = "/api/v1/auth/users/{id}",
    tag = "Auth - RBAC & Admin",
    params(("id" = i64, Path, description = "User ID")),
    responses(
        (status = 200, description = "User soft deleted (Admin only)", body = MessageResponse),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 403, description = "Forbidden", body = AppErrorSchema),
        (status = 404, description = "User not found", body = ErrorResponse)
    )
)]
async fn soft_delete_user_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    soft_delete_user(&pool, id, claims.sub).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "User deleted".to_string(),
        }),
    )
        .into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/roles",
    tag = "Auth - RBAC & Admin",
    responses(
        (status = 200, description = "List roles (Admin only)", body = Vec<RoleItem>),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 403, description = "Forbidden", body = AppErrorSchema)
    )
)]
async fn list_roles_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = list_roles(&pool).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/permissions",
    tag = "Auth - RBAC & Admin",
    responses(
        (status = 200, description = "List permissions (Admin only)", body = Vec<PermissionItem>),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 403, description = "Forbidden", body = AppErrorSchema)
    )
)]
async fn list_permissions_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = list_permissions(&pool).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/roles/{id}/permissions",
    tag = "Auth - RBAC & Admin",
    params(("id" = i16, Path, description = "Role ID")),
    request_body = AssignRolePermissionsRequest,
    responses(
        (status = 200, description = "Role permissions updated (Admin only)", body = MessageResponse),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 403, description = "Forbidden", body = AppErrorSchema),
        (status = 404, description = "Role not found", body = ErrorResponse)
    )
)]
async fn assign_role_permissions_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Path(id): Path<i16>,
    Json(payload): Json<AssignRolePermissionsRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    assign_role_permissions(&pool, id, &payload).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Role permissions updated".to_string(),
        }),
    )
        .into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/audit-logs",
    tag = "Auth - RBAC & Admin",
    params(AuditLogQuery),
    responses(
        (status = 200, description = "List auth audit logs (Admin only)", body = Vec<AuditLogItem>),
        (status = 401, description = "Unauthorized", body = AppErrorSchema),
        (status = 403, description = "Forbidden", body = AppErrorSchema)
    )
)]
async fn list_audit_logs_handler(
    State(pool): State<Pool<Postgres>>,
    Extension(claims): Extension<JwtClaims>,
    Query(q): Query<AuditLogQuery>,
) -> Result<impl IntoResponse, AppError> {
    require_admin_claims(&claims)?;
    let res = list_audit_logs(&pool, q.user_id, q.event_type.as_deref(), q.limit).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}
