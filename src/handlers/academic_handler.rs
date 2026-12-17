use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
};
use serde::Deserialize;
use sqlx::{Pool, Postgres};
use utoipa::{IntoParams, OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

use crate::academic_ops::{
    AcademicTermItem, AcademicYearItem, AcademicYearRolloverRequest, AcademicYearRolloverResponse,
    AdmissionPeriodItem, AdmissionQuotaItem, AdmissionSummaryItem, AutoAssignClassesRequest,
    AutoAssignClassesResponse, CalculateCountResponse, CalculateSubjectSummariesRequest,
    CalculateTermReportsRequest, ClassRoomAvailabilityItem, ClassRoomItem,
    CreateAcademicTermRequest, CreateAcademicYearRequest, CreateClassRoomRequest,
    CreateGradeComponentRequest, CreateGradeLevelRequest, CreateSubjectRequest,
    CreateTeacherRequest, CreateTeachingAssignmentRequest, GradeComponentItem, GradeLevelItem,
    StudentGradeItem, SubjectItem, TeacherApplicationItem, TeacherItem, TeacherVacancyItem,
    TeachingAssignmentItem, TransferDecisionRequest, TransferItem, UpdateReportAttendanceRequest,
    UpsertStudentGradeRequest, VerifyDocumentRequest, VerifyDocumentResponse, auto_assign_classes,
    calculate_subject_summaries, calculate_term_reports, create_academic_term,
    create_academic_year, create_class_room, create_grade_component, create_grade_level,
    create_subject, create_teacher, create_teaching_assignment, decide_transfer,
    get_admission_detail, get_classroom_availability, list_academic_terms, list_academic_years,
    list_admission_periods, list_admission_quotas, list_admissions, list_class_rooms,
    list_grade_components, list_grade_levels, list_subjects, list_teacher_applications,
    list_teacher_vacancies, list_teachers, list_teaching_assignments, list_transfers,
    rollover_academic_year, update_report_attendance, upsert_student_grade,
    verify_admission_document,
};

use crate::academic::{
    AdmissionDecisionRequest, AdmissionDocumentRequest, AdmissionDocumentResponse,
    AdmissionPeriodResponse, AdmissionQuotaResponse, AdmissionResponse,
    CreateAdmissionPeriodRequest, CreateTeacherApplicationRequest, CreateTeacherVacancyRequest,
    CreateTransferRequest, EnrollStudent, EnrollmentResponse, RegisterAdmission,
    StudentDetailResponse, TeacherApplicationDecisionRequest, TeacherApplicationResponse,
    TeacherVacancyResponse, TermReportResponse, TransferGradeConversionRequest, TransferResponse,
    UpsertAdmissionQuotaRequest, add_admission_document, add_transfer_grade_conversion,
    create_admission, create_admission_period, create_teacher_application, create_teacher_vacancy,
    create_transfer, decide_admission, decide_teacher_application, enroll_student, get_student,
    get_term_report, publish_term_report, upsert_admission_quota,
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
        list_admissions_handler,
        get_admission_detail_handler,
        create_admission_period_handler,
        list_admission_periods_handler,
        upsert_admission_quota_handler,
        list_admission_quotas_handler,
        decide_admission_handler,
        add_admission_document_handler,
        verify_admission_document_handler,
        create_transfer_handler,
        list_transfers_handler,
        decide_transfer_handler,
        add_transfer_grade_conversion_handler,
        create_teacher_vacancy_handler,
        list_teacher_vacancies_handler,
        create_teacher_application_handler,
        list_teacher_applications_handler,
        decide_teacher_application_handler,
        list_academic_years_handler,
        create_academic_year_handler,
        list_academic_terms_handler,
        create_academic_term_handler,
        list_grade_levels_handler,
        create_grade_level_handler,
        list_subjects_handler,
        create_subject_handler,
        list_class_rooms_handler,
        create_class_room_handler,
        get_classroom_availability_handler,
        list_teachers_handler,
        create_teacher_handler,
        list_teaching_assignments_handler,
        create_teaching_assignment_handler,
        auto_assign_classes_handler,
        rollover_academic_year_handler,
        list_grade_components_handler,
        create_grade_component_handler,
        upsert_student_grade_handler,
        calculate_subject_summaries_handler,
        update_report_attendance_handler,
        calculate_term_reports_handler,
        enroll_student_handler,
        get_student_handler,
        publish_term_report_handler,
        get_term_report_handler,
    ),
    components(schemas(
        CreateAdmissionRequest,
        RegisterAdmission,
        AdmissionResponse,
        AdmissionSummaryItem,
        CreateAdmissionPeriodRequest,
        AdmissionPeriodResponse,
        AdmissionPeriodItem,
        UpsertAdmissionQuotaRequest,
        AdmissionQuotaResponse,
        AdmissionQuotaItem,
        AdmissionDecisionRequest,
        AdmissionDocumentRequest,
        AdmissionDocumentResponse,
        VerifyDocumentRequest,
        VerifyDocumentResponse,
        CreateTransferRequest,
        TransferResponse,
        TransferItem,
        TransferDecisionRequest,
        TransferGradeConversionRequest,
        CreateTeacherVacancyRequest,
        TeacherVacancyResponse,
        TeacherVacancyItem,
        CreateTeacherApplicationRequest,
        TeacherApplicationResponse,
        TeacherApplicationItem,
        TeacherApplicationDecisionRequest,
        AcademicYearItem,
        CreateAcademicYearRequest,
        AcademicTermItem,
        CreateAcademicTermRequest,
        GradeLevelItem,
        CreateGradeLevelRequest,
        SubjectItem,
        CreateSubjectRequest,
        ClassRoomItem,
        CreateClassRoomRequest,
        ClassRoomAvailabilityItem,
        TeacherItem,
        CreateTeacherRequest,
        TeachingAssignmentItem,
        CreateTeachingAssignmentRequest,
        AutoAssignClassesRequest,
        AutoAssignClassesResponse,
        AcademicYearRolloverRequest,
        AcademicYearRolloverResponse,
        GradeComponentItem,
        CreateGradeComponentRequest,
        UpsertStudentGradeRequest,
        StudentGradeItem,
        CalculateSubjectSummariesRequest,
        CalculateCountResponse,
        UpdateReportAttendanceRequest,
        CalculateTermReportsRequest,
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
        .route(
            "/admissions",
            get(list_admissions_handler).post(create_admission_handler),
        )
        .route("/admissions/{id}", get(get_admission_detail_handler))
        .route(
            "/admission-periods",
            get(list_admission_periods_handler).post(create_admission_period_handler),
        )
        .route(
            "/admission-periods/{id}/quotas",
            get(list_admission_quotas_handler),
        )
        .route("/admission-quotas", post(upsert_admission_quota_handler))
        .route("/admissions/{id}/decision", put(decide_admission_handler))
        .route(
            "/admissions/{id}/documents",
            post(add_admission_document_handler),
        )
        .route(
            "/admission-documents/{id}/verify",
            put(verify_admission_document_handler),
        )
        .route(
            "/transfers",
            get(list_transfers_handler).post(create_transfer_handler),
        )
        .route("/transfers/{id}/decision", put(decide_transfer_handler))
        .route(
            "/transfers/{id}/grade-conversions",
            post(add_transfer_grade_conversion_handler),
        )
        .route(
            "/teacher-vacancies",
            get(list_teacher_vacancies_handler).post(create_teacher_vacancy_handler),
        )
        .route(
            "/teacher-applications",
            get(list_teacher_applications_handler).post(create_teacher_application_handler),
        )
        .route(
            "/teacher-applications/{id}/decision",
            put(decide_teacher_application_handler),
        )
        .route(
            "/academic-years",
            get(list_academic_years_handler).post(create_academic_year_handler),
        )
        .route(
            "/academic-years/{id}/rollover",
            post(rollover_academic_year_handler),
        )
        .route(
            "/academic-terms",
            get(list_academic_terms_handler).post(create_academic_term_handler),
        )
        .route(
            "/grade-levels",
            get(list_grade_levels_handler).post(create_grade_level_handler),
        )
        .route(
            "/subjects",
            get(list_subjects_handler).post(create_subject_handler),
        )
        .route(
            "/class-rooms",
            get(list_class_rooms_handler).post(create_class_room_handler),
        )
        .route(
            "/class-rooms/availability",
            get(get_classroom_availability_handler),
        )
        .route(
            "/class-rooms/auto-assign",
            post(auto_assign_classes_handler),
        )
        .route(
            "/teachers",
            get(list_teachers_handler).post(create_teacher_handler),
        )
        .route(
            "/teaching-assignments",
            get(list_teaching_assignments_handler).post(create_teaching_assignment_handler),
        )
        .route(
            "/grade-components",
            get(list_grade_components_handler).post(create_grade_component_handler),
        )
        .route("/student-grades", post(upsert_student_grade_handler))
        .route(
            "/subject-summaries/calculate",
            post(calculate_subject_summaries_handler),
        )
        .route(
            "/reports/{id}/attendance",
            put(update_report_attendance_handler),
        )
        .route("/reports/calculate", post(calculate_term_reports_handler))
        .route("/enrollments", post(enroll_student_handler))
        .route("/students/{id}", get(get_student_handler))
        .route(
            "/reports/{report_id}/publish",
            put(publish_term_report_handler),
        )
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
    tag = "Academic - Admissions (PPDB)",
    // header(name="Authorization", description="Bearer token", required = true),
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
    let res = create_admission(&pool, &payload.admission, Some(payload.applicant_user_id)).await?;
    Ok((StatusCode::CREATED, Json(res)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/v1/academic/enrollments",
    tag = "Academic - Grading & Reports",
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
    tag = "Academic - Grading & Reports",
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
    tag = "Academic - Grading & Reports",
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
        Ok(()) => Ok((
            StatusCode::OK,
            Json(MessageResponse {
                message: crate::tr!("academic.term_report_publish_updated"),
            }),
        )
            .into_response()),
        Err(err) => Err(AppError::bad_request(err)),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/academic/students/{student_id}/reports/{academic_term_id}",
    tag = "Academic - Grading & Reports",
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

#[utoipa::path(post, path="/api/v1/academic/admission-periods", tag="Academic - Admissions (PPDB)", request_body=CreateAdmissionPeriodRequest, responses((status=201, body=AdmissionPeriodResponse), (status=400, body=ErrorResponse)))]
async fn create_admission_period_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateAdmissionPeriodRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_admission_period(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}
#[utoipa::path(post, path="/api/v1/academic/admission-quotas", tag="Academic - Admissions (PPDB)", request_body=UpsertAdmissionQuotaRequest, responses((status=200, body=AdmissionQuotaResponse), (status=400, body=ErrorResponse)))]
async fn upsert_admission_quota_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<UpsertAdmissionQuotaRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = upsert_admission_quota(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}
#[utoipa::path(put, path="/api/v1/academic/admissions/{id}/decision", tag="Academic - Admissions (PPDB)", params(("id"=i64, Path, description="Admission ID")), request_body=AdmissionDecisionRequest, responses((status=200, body=AdmissionResponse), (status=400, body=ErrorResponse), (status=404, body=ErrorResponse)))]
async fn decide_admission_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(payload): Json<AdmissionDecisionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = decide_admission(&pool, id, &payload).await.map_err(|e| {
        if e.contains("not found") || e.to_lowercase().contains("tidak ditemukan") {
            AppError::not_found(e)
        } else {
            AppError::bad_request(e)
        }
    })?;
    Ok((StatusCode::OK, Json(res)))
}
#[utoipa::path(post, path="/api/v1/academic/admissions/{id}/documents", tag="Academic - Admissions (PPDB)", params(("id"=i64, Path, description="Admission ID")), request_body=AdmissionDocumentRequest, responses((status=201, body=AdmissionDocumentResponse), (status=400, body=ErrorResponse)))]
async fn add_admission_document_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(mut payload): Json<AdmissionDocumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    payload.admission_id = id;
    let res = add_admission_document(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}
#[utoipa::path(post, path="/api/v1/academic/transfers", tag="Academic - Transfers", request_body=CreateTransferRequest, responses((status=201, body=TransferResponse), (status=400, body=ErrorResponse)))]
async fn create_transfer_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateTransferRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_transfer(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}
#[utoipa::path(post, path="/api/v1/academic/transfers/{id}/grade-conversions", tag="Academic - Transfers", params(("id"=i64, Path, description="Transfer ID")), request_body=TransferGradeConversionRequest, responses((status=201, body=MessageResponse), (status=400, body=ErrorResponse)))]
async fn add_transfer_grade_conversion_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(mut payload): Json<TransferGradeConversionRequest>,
) -> Result<impl IntoResponse, AppError> {
    payload.transfer_id = id;
    let cid = add_transfer_grade_conversion(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((
        StatusCode::CREATED,
        Json(MessageResponse {
            message: format!("Transfer grade conversion saved (id={cid})"),
        }),
    ))
}
#[utoipa::path(post, path="/api/v1/academic/teacher-vacancies", tag="Academic - Teacher Recruitment", request_body=CreateTeacherVacancyRequest, responses((status=201, body=TeacherVacancyResponse), (status=400, body=ErrorResponse)))]
async fn create_teacher_vacancy_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateTeacherVacancyRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_teacher_vacancy(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}
#[utoipa::path(post, path="/api/v1/academic/teacher-applications", tag="Academic - Teacher Recruitment", request_body=CreateTeacherApplicationRequest, responses((status=201, body=TeacherApplicationResponse), (status=400, body=ErrorResponse)))]
async fn create_teacher_application_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateTeacherApplicationRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_teacher_application(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}
#[utoipa::path(put, path="/api/v1/academic/teacher-applications/{id}/decision", tag="Academic - Teacher Recruitment", params(("id"=i64, Path, description="Teacher application ID")), request_body=TeacherApplicationDecisionRequest, responses((status=200, body=TeacherApplicationResponse), (status=400, body=ErrorResponse), (status=404, body=ErrorResponse)))]
async fn decide_teacher_application_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(payload): Json<TeacherApplicationDecisionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = decide_teacher_application(&pool, id, &payload)
        .await
        .map_err(|e| {
            if e.contains("not found") || e.to_lowercase().contains("tidak ditemukan") {
                AppError::not_found(e)
            } else {
                AppError::bad_request(e)
            }
        })?;
    Ok((StatusCode::OK, Json(res)))
}

#[derive(Debug, Deserialize, IntoParams)]
struct YearQuery {
    academic_year_id: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
struct YearStatusQuery {
    academic_year_id: Option<i64>,
    status: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
struct VacancyStatusQuery {
    vacancy_id: Option<i64>,
    status: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
struct AvailabilityQuery {
    academic_year_id: i64,
    grade_level_id: Option<i16>,
}

#[derive(Debug, Deserialize, IntoParams)]
struct GradeComponentQuery {
    academic_term_id: Option<i64>,
    teaching_assignment_id: Option<i64>,
}

#[utoipa::path(get, path="/api/v1/academic/admissions", tag="Academic - Admissions (PPDB)", params(YearStatusQuery), responses((status=200, body=Vec<AdmissionSummaryItem>)))]
async fn list_admissions_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<YearStatusQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_admissions(&pool, q.academic_year_id, q.status.as_deref())
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/admissions/{id}", tag="Academic - Admissions (PPDB)", params(("id"=i64, Path, description="Admission ID")), responses((status=200, body=AdmissionSummaryItem), (status=404, body=ErrorResponse)))]
async fn get_admission_detail_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let res = get_admission_detail(&pool, id)
        .await
        .map_err(AppError::not_found)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/admission-periods", tag="Academic - Admissions (PPDB)", params(YearQuery), responses((status=200, body=Vec<AdmissionPeriodItem>)))]
async fn list_admission_periods_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<YearQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_admission_periods(&pool, q.academic_year_id)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/admission-periods/{id}/quotas", tag="Academic - Admissions (PPDB)", params(("id"=i64, Path, description="Admission period ID")), responses((status=200, body=Vec<AdmissionQuotaItem>)))]
async fn list_admission_quotas_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_admission_quotas(&pool, id)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(put, path="/api/v1/academic/admission-documents/{id}/verify", tag="Academic - Admissions (PPDB)", params(("id"=i64, Path, description="Admission document ID")), request_body=VerifyDocumentRequest, responses((status=200, body=VerifyDocumentResponse), (status=404, body=ErrorResponse)))]
async fn verify_admission_document_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(payload): Json<VerifyDocumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = verify_admission_document(&pool, id, &payload)
        .await
        .map_err(AppError::not_found)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/transfers", tag="Academic - Transfers", params(YearStatusQuery), responses((status=200, body=Vec<TransferItem>)))]
async fn list_transfers_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<YearStatusQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_transfers(&pool, q.academic_year_id, q.status.as_deref())
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(put, path="/api/v1/academic/transfers/{id}/decision", tag="Academic - Transfers", params(("id"=i64, Path, description="Transfer ID")), request_body=TransferDecisionRequest, responses((status=200, body=TransferItem), (status=404, body=ErrorResponse)))]
async fn decide_transfer_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(payload): Json<TransferDecisionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = decide_transfer(&pool, id, &payload)
        .await
        .map_err(AppError::not_found)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/teacher-vacancies", tag="Academic - Teacher Recruitment", params(YearStatusQuery), responses((status=200, body=Vec<TeacherVacancyItem>)))]
async fn list_teacher_vacancies_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<YearStatusQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_teacher_vacancies(&pool, q.academic_year_id, q.status.as_deref())
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/teacher-applications", tag="Academic - Teacher Recruitment", params(VacancyStatusQuery), responses((status=200, body=Vec<TeacherApplicationItem>)))]
async fn list_teacher_applications_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<VacancyStatusQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_teacher_applications(&pool, q.vacancy_id, q.status.as_deref())
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/academic-years", tag="Academic - Master Data", responses((status=200, body=Vec<AcademicYearItem>)))]
async fn list_academic_years_handler(
    State(pool): State<Pool<Postgres>>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_academic_years(&pool)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/academic-years", tag="Academic - Master Data", request_body=CreateAcademicYearRequest, responses((status=201, body=AcademicYearItem)))]
async fn create_academic_year_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateAcademicYearRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_academic_year(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/academic-terms", tag="Academic - Master Data", params(YearQuery), responses((status=200, body=Vec<AcademicTermItem>)))]
async fn list_academic_terms_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<YearQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_academic_terms(&pool, q.academic_year_id)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/academic-terms", tag="Academic - Master Data", request_body=CreateAcademicTermRequest, responses((status=201, body=AcademicTermItem)))]
async fn create_academic_term_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateAcademicTermRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_academic_term(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/grade-levels", tag="Academic - Master Data", responses((status=200, body=Vec<GradeLevelItem>)))]
async fn list_grade_levels_handler(
    State(pool): State<Pool<Postgres>>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_grade_levels(&pool)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/grade-levels", tag="Academic - Master Data", request_body=CreateGradeLevelRequest, responses((status=201, body=GradeLevelItem)))]
async fn create_grade_level_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateGradeLevelRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_grade_level(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/subjects", tag="Academic - Master Data", responses((status=200, body=Vec<SubjectItem>)))]
async fn list_subjects_handler(
    State(pool): State<Pool<Postgres>>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_subjects(&pool).await.map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/subjects", tag="Academic - Master Data", request_body=CreateSubjectRequest, responses((status=201, body=SubjectItem)))]
async fn create_subject_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateSubjectRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_subject(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/class-rooms", tag="Academic - Master Data", params(YearQuery), responses((status=200, body=Vec<ClassRoomItem>)))]
async fn list_class_rooms_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<YearQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_class_rooms(&pool, q.academic_year_id)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/class-rooms", tag="Academic - Master Data", request_body=CreateClassRoomRequest, responses((status=201, body=ClassRoomItem)))]
async fn create_class_room_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateClassRoomRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_class_room(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/class-rooms/availability", tag="Academic - Master Data", params(AvailabilityQuery), responses((status=200, body=Vec<ClassRoomAvailabilityItem>)))]
async fn get_classroom_availability_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<AvailabilityQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = get_classroom_availability(&pool, q.academic_year_id, q.grade_level_id)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/teachers", tag="Academic - Master Data", responses((status=200, body=Vec<TeacherItem>)))]
async fn list_teachers_handler(
    State(pool): State<Pool<Postgres>>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_teachers(&pool).await.map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/teachers", tag="Academic - Master Data", request_body=CreateTeacherRequest, responses((status=201, body=TeacherItem)))]
async fn create_teacher_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateTeacherRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_teacher(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/teaching-assignments", tag="Academic - Master Data", params(YearQuery), responses((status=200, body=Vec<TeachingAssignmentItem>)))]
async fn list_teaching_assignments_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<YearQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_teaching_assignments(&pool, q.academic_year_id)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/teaching-assignments", tag="Academic - Master Data", request_body=CreateTeachingAssignmentRequest, responses((status=201, body=TeachingAssignmentItem)))]
async fn create_teaching_assignment_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateTeachingAssignmentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_teaching_assignment(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/class-rooms/auto-assign", tag="Academic - Master Data", request_body=AutoAssignClassesRequest, responses((status=200, body=AutoAssignClassesResponse), (status=400, body=ErrorResponse)))]
async fn auto_assign_classes_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<AutoAssignClassesRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = auto_assign_classes(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/academic-years/{id}/rollover", tag="Academic - Master Data", params(("id"=i64, Path, description="Source academic year ID")), request_body=AcademicYearRolloverRequest, responses((status=200, body=AcademicYearRolloverResponse)))]
async fn rollover_academic_year_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(payload): Json<AcademicYearRolloverRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = rollover_academic_year(&pool, id, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(get, path="/api/v1/academic/grade-components", tag="Academic - Grading & Reports", params(GradeComponentQuery), responses((status=200, body=Vec<GradeComponentItem>)))]
async fn list_grade_components_handler(
    State(pool): State<Pool<Postgres>>,
    Query(q): Query<GradeComponentQuery>,
) -> Result<impl IntoResponse, AppError> {
    let res = list_grade_components(&pool, q.academic_term_id, q.teaching_assignment_id)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/grade-components", tag="Academic - Grading & Reports", request_body=CreateGradeComponentRequest, responses((status=201, body=GradeComponentItem)))]
async fn create_grade_component_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CreateGradeComponentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = create_grade_component(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/student-grades", tag="Academic - Grading & Reports", request_body=UpsertStudentGradeRequest, responses((status=200, body=StudentGradeItem)))]
async fn upsert_student_grade_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<UpsertStudentGradeRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = upsert_student_grade(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(post, path="/api/v1/academic/subject-summaries/calculate", tag="Academic - Grading & Reports", request_body=CalculateSubjectSummariesRequest, responses((status=200, body=CalculateCountResponse)))]
async fn calculate_subject_summaries_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CalculateSubjectSummariesRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = calculate_subject_summaries(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}

#[utoipa::path(put, path="/api/v1/academic/reports/{id}/attendance", tag="Academic - Grading & Reports", params(("id"=i64, Path, description="Term report ID")), request_body=UpdateReportAttendanceRequest, responses((status=200, body=MessageResponse), (status=404, body=ErrorResponse)))]
async fn update_report_attendance_handler(
    State(pool): State<Pool<Postgres>>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateReportAttendanceRequest>,
) -> Result<impl IntoResponse, AppError> {
    update_report_attendance(&pool, id, &payload)
        .await
        .map_err(AppError::not_found)?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Report attendance updated".to_string(),
        }),
    ))
}

#[utoipa::path(post, path="/api/v1/academic/reports/calculate", tag="Academic - Grading & Reports", request_body=CalculateTermReportsRequest, responses((status=200, body=CalculateCountResponse)))]
async fn calculate_term_reports_handler(
    State(pool): State<Pool<Postgres>>,
    Json(payload): Json<CalculateTermReportsRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = calculate_term_reports(&pool, &payload)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::OK, Json(res)))
}
