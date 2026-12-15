use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use serde::Deserialize;
use sqlx::{Pool, Postgres};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

use crate::academic::{
    create_admission, enroll_student, get_student, get_term_report, publish_term_report,
    AdmissionResponse, EnrollStudent, EnrollmentResponse, RegisterAdmission, StudentDetailResponse,
    TermReportResponse,
};
use crate::errors::{AppError, AppErrorSchema};
use crate::routes::{ErrorResponse, MessageResponse};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAdmissionRequest {
    pub applicant_user_id: i64,
    pub admission: RegisterAdmission,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PublishReportRequest {
    pub published: bool,
    pub decided_by_teacher_id: i64,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        create_admission_handler,
        enroll_student_handler,
        get_student_handler,
        publish_term_report_handler,
        get_term_report_handler,
    ),
    components(schemas(
        CreateAdmissionRequest,
        RegisterAdmission,
        AdmissionResponse,
        EnrollStudent,
        EnrollmentResponse,
        StudentDetailResponse,
        PublishReportRequest,
        TermReportResponse,
        MessageResponse,
        ErrorResponse,
        AppErrorSchema,
    )),
    tags(
        (name = "Academic", description = "PPDB admissions, student enrollment, student profiles, and term reports")
    ),
    info(
        title = "AlurDidik Academic API",
        version = "1.0.0",
        description = "Academic operations endpoints for academic_schema"
    )
)]
pub struct AcademicApiDoc;

pub fn academic_router(pool: Pool<Postgres>) -> Router {
    Router::new()
        .route("/admissions", post(create_admission_handler))
        .route("/enrollments", post(enroll_student_handler))
        .route("/students/{id}", get(get_student_handler))
        .route("/reports/{report_id}/publish", put(publish_term_report_handler))
        .route(
            "/students/{student_id}/reports/{academic_term_id}",
            get(get_term_report_handler),
        )
        .with_state(pool)
}

pub fn academic_swagger() -> SwaggerUi {
    SwaggerUi::new("/api/v1/academic/docs")
        .url("/api/v1/academic/openapi.json", AcademicApiDoc::openapi())
}

#[utoipa::path(
    post,
    path = "/api/v1/academic/admissions",
    tag = "Academic",
    request_body = CreateAdmissionRequest,
    responses(
        (status = 201, description = "Admission created", body = AdmissionResponse),
        (status = 400, description = "Invalid admission payload", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn create_admission_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateAdmissionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_admission(&pool, &payload.admission, payload.applicant_user_id).await?;
    Ok((StatusCode::CREATED, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/academic/enrollments",
    tag = "Academic",
    request_body = EnrollStudent,
    responses(
        (status = 201, description = "Student enrolled", body = EnrollmentResponse),
        (status = 400, description = "Admission not accepted or invalid payload", body = ErrorResponse),
        (status = 404, description = "Admission not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn enroll_student_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<EnrollStudent>,
) -> Result<impl IntoResponse, AppError> {
    let res = enroll_student(&pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(res)).into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/academic/students/{id}",
    tag = "Academic",
    params(
        ("id" = i64, Path, description = "Student ID")
    ),
    responses(
        (status = 200, description = "Student details", body = StudentDetailResponse),
        (status = 404, description = "Student not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn get_student_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let res = get_student(&pool, id).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}

#[utoipa::path(
    put,
    path = "/api/v1/academic/reports/{report_id}/publish",
    tag = "Academic",
    params(
        ("report_id" = i64, Path, description = "Term report ID")
    ),
    request_body = PublishReportRequest,
    responses(
        (status = 200, description = "Term report publish status updated", body = MessageResponse),
        (status = 400, description = "Failed to update report", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn publish_term_report_handler(
    State(pool): State<Pool<Postgres>>,
    Path(report_id): Path<i64>,
    Json(payload): Json<PublishReportRequest>,
) -> Result<impl IntoResponse, AppError> {
    match publish_term_report(
        &pool,
        report_id,
        payload.published,
        payload.decided_by_teacher_id,
    )
    .await
    {
        Ok(()) => {
            Ok((
                StatusCode::OK,
                Json(MessageResponse {
                    message: crate::tr!("academic.term_report_publish_updated"),
                }),
            )
                .into_response())
        }
        Err(err) => Err(AppError::bad_request(err)),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/academic/students/{student_id}/reports/{academic_term_id}",
    tag = "Academic",
    params(
        ("student_id" = i64, Path, description = "Student ID"),
        ("academic_term_id" = i64, Path, description = "Academic Term ID")
    ),
    responses(
        (status = 200, description = "Student term report", body = TermReportResponse),
        (status = 404, description = "Term report not found", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = AppErrorSchema),
        (status = 500, description = "Internal server error", body = AppErrorSchema)
    )
)]
async fn get_term_report_handler(
    State(pool): State<Pool<Postgres>>,
    Path((student_id, academic_term_id)): Path<(i64, i64)>,
) -> Result<impl IntoResponse, AppError> {
    let res = get_term_report(&pool, student_id, academic_term_id).await?;
    Ok((StatusCode::OK, Json(res)).into_response())
}
