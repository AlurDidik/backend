use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::middleware;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::{Pool, Postgres};
use utoipa::{IntoParams, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

use crate::academic::{
    AdmissionDocumentRequest, AdmissionDocumentResponse, AdmissionResponse, RegisterAdmission,
    add_public_admission_document, create_admission,
};
use crate::academic_ops::{
    AcademicYearItem, AdmissionPeriodItem, AdmissionQuotaItem, GradeLevelItem,
    PublicAdmissionDocumentItem, PublicAdmissionStatusHistoryItem, PublicAdmissionStatusItem,
    get_public_admission_status, list_active_academic_years, list_active_admission_periods,
    list_active_admission_quotas, list_public_grade_levels, resolve_public_admission_id,
};
use crate::dtos::ErrorResponse;
use crate::error::{AppError, AppErrorSchema};
use crate::utils::rate_limit::{IpRateLimiter, ip_rate_limit_middleware};

#[derive(Debug, Deserialize, IntoParams)]
pub struct PublicPeriodQuery {
    pub academic_year_id: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PublicStatusQuery {
    pub registration_number: String,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        list_public_academic_years_handler,
        list_public_grade_levels_handler,
        list_public_periods_handler,
        list_public_quotas_handler,
        register_public_ppdb_handler,
        upload_public_ppdb_document_handler,
        upload_public_ppdb_document_by_reg_handler,
        check_public_ppdb_status_handler,
    ),
    components(schemas(
        AcademicYearItem,
        GradeLevelItem,
        AdmissionPeriodItem,
        AdmissionQuotaItem,
        RegisterAdmission,
        AdmissionResponse,
        AdmissionDocumentRequest,
        AdmissionDocumentResponse,
        PublicAdmissionDocumentItem,
        PublicAdmissionStatusHistoryItem,
        PublicAdmissionStatusItem,
        ErrorResponse,
        AppErrorSchema,
    )),
    tags(
        (name = "PPDB Public - Reference", description = "Public reference data for PPDB (years, grade levels, periods, quotas)"),
        (name = "PPDB Public - Registration", description = "Public PPDB registration, document upload, and status check")
    ),
    info(
        title = "AlurDidik PPDB Public API",
        version = "1.0.0",
        description = "Publicly accessible endpoints for the PPDB registration journey"
    )
)]
pub struct PpdbPublicApiDoc;

/// Build the public PPDB router (no authentication required, per-IP rate limited).
pub fn ppdb_public_router(pool: Pool<Postgres>) -> Router {
    let max_requests = std::env::var("PPDB_RATE_LIMIT_MAX_REQUESTS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(30);
    let window_secs = std::env::var("PPDB_RATE_LIMIT_WINDOW_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(60);

    let limiter = IpRateLimiter::new(max_requests, window_secs);

    Router::new()
        .route("/academic-years", get(list_public_academic_years_handler))
        .route("/grade-levels", get(list_public_grade_levels_handler))
        .route("/periods", get(list_public_periods_handler))
        .route("/periods/{id}/quotas", get(list_public_quotas_handler))
        .route("/admissions", post(register_public_ppdb_handler))
        .route(
            "/admissions/{id}/documents",
            post(upload_public_ppdb_document_handler),
        )
        .route(
            "/registrations/{registration_number}/documents",
            post(upload_public_ppdb_document_by_reg_handler),
        )
        .route("/status", get(check_public_ppdb_status_handler))
        .route_layer(middleware::from_fn_with_state(
            limiter,
            ip_rate_limit_middleware,
        ))
        .with_state(pool)
}

/// Swagger UI for the public PPDB API.
pub fn ppdb_public_swagger() -> SwaggerUi {
    SwaggerUi::new("/api/v1/public/ppdb/docs").url(
        "/api/v1/public/ppdb/openapi.json",
        PpdbPublicApiDoc::openapi(),
    )
}

#[utoipa::path(
    get,
    path = "/api/v1/public/ppdb/academic-years",
    tag = "PPDB Public - Reference",
    responses(
        (status = 200, description = "Active academic years for PPDB registration", body = Vec<AcademicYearItem>),
        (status = 429, description = "Rate limit exceeded (try again after retry_after_seconds)", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn list_public_academic_years_handler(
    State(pool): State<Pool<Postgres>>,
) -> Result<impl IntoResponse, AppError> {
    let items = list_active_academic_years(&pool).await?;
    Ok((StatusCode::OK, Json(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/ppdb/grade-levels",
    tag = "PPDB Public - Reference",
    responses(
        (status = 200, description = "Available grade levels for PPDB registration", body = Vec<GradeLevelItem>),
        (status = 429, description = "Rate limit exceeded (try again after retry_after_seconds)", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn list_public_grade_levels_handler(
    State(pool): State<Pool<Postgres>>,
) -> Result<impl IntoResponse, AppError> {
    let items = list_public_grade_levels(&pool).await?;
    Ok((StatusCode::OK, Json(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/ppdb/periods",
    tag = "PPDB Public - Reference",
    params(PublicPeriodQuery),
    responses(
        (status = 200, description = "Active PPDB admission periods", body = Vec<AdmissionPeriodItem>),
        (status = 429, description = "Rate limit exceeded (try again after retry_after_seconds)", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn list_public_periods_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<PublicPeriodQuery>,
) -> Result<impl IntoResponse, AppError> {
    let items = list_active_admission_periods(&pool, q.academic_year_id).await?;
    Ok((StatusCode::OK, Json(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/ppdb/periods/{id}/quotas",
    tag = "PPDB Public - Reference",
    params(("id" = i64, Path, description = "Admission period ID")),
    responses(
        (status = 200, description = "Active PPDB quotas for the period", body = Vec<AdmissionQuotaItem>),
        (status = 429, description = "Rate limit exceeded (try again after retry_after_seconds)", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn list_public_quotas_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let items = list_active_admission_quotas(&pool, id).await?;
    Ok((StatusCode::OK, Json(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/public/ppdb/admissions",
    tag = "PPDB Public - Registration",
    request_body = RegisterAdmission,
    responses(
        (status = 201, description = "PPDB registration submitted", body = AdmissionResponse),
        (status = 400, description = "Invalid registration payload", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn register_public_ppdb_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<RegisterAdmission>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_admission(&pool, &payload, None).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(
    post,
    path = "/api/v1/public/ppdb/admissions/{id}/documents",
    tag = "PPDB Public - Registration",
    params(("id" = i64, Path, description = "Admission ID")),
    request_body = AdmissionDocumentRequest,
    responses(
        (status = 201, description = "PPDB document attached", body = AdmissionDocumentResponse),
        (status = 400, description = "Invalid document payload or closed admission", body = ErrorResponse),
        (status = 404, description = "Admission not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema)
    )
)]
async fn upload_public_ppdb_document_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(mut payload): Json<AdmissionDocumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    payload.admission_id = id;
    let res = add_public_admission_document(&pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(
    post,
    path = "/api/v1/public/ppdb/registrations/{registration_number}/documents",
    tag = "PPDB Public - Registration",
    params(("registration_number" = String, Path, description = "PPDB registration number (e.g. PPDB-XXXXXXXX)")),
    request_body = AdmissionDocumentRequest,
    responses(
        (status = 201, description = "PPDB document attached", body = AdmissionDocumentResponse),
        (status = 400, description = "Invalid document payload or closed admission", body = ErrorResponse),
        (status = 404, description = "Registration not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema)
    )
)]
async fn upload_public_ppdb_document_by_reg_handler(
    State(pool): State<Pool<Postgres>>,
    Path(registration_number): Path<String>,
    Json(mut payload): Json<AdmissionDocumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let admission_id = resolve_public_admission_id(&pool, &registration_number).await?;
    payload.admission_id = admission_id;
    let res = add_public_admission_document(&pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/ppdb/status",
    tag = "PPDB Public - Registration",
    params(PublicStatusQuery),
    responses(
        (status = 200, description = "PPDB registration status", body = PublicAdmissionStatusItem),
        (status = 400, description = "Missing registration_number", body = ErrorResponse),
        (status = 404, description = "Registration not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded (try again after retry_after_seconds)", body = AppErrorSchema)
    )
)]
async fn check_public_ppdb_status_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<PublicStatusQuery>,
) -> Result<impl IntoResponse, AppError> {
    let status = get_public_admission_status(&pool, &q.registration_number).await?;
    Ok((StatusCode::OK, Json(status)))
}
