use crate::error::AppError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Pool, Postgres};
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionSummaryItem {
    pub id: i64,
    pub registration_number: String,
    pub academic_year_id: i64,
    pub full_name: String,
    pub gender: String,
    pub admission_track: String,
    pub status: String,
    pub target_grade_level_id: Option<i16>,
    pub target_class_room_id: Option<i64>,
    pub submitted_at: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionPeriodItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub name: String,
    pub grade_level_id: Option<i16>,
    pub admission_type: String,
    pub registration_start_at: String,
    pub registration_end_at: String,
    pub is_active: bool,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionQuotaItem {
    pub id: i64,
    pub admission_period_id: i64,
    pub track: String,
    pub grade_level_id: Option<i16>,
    pub quota_total: i32,
    pub quota_used: i32,
    pub quota_remaining: i32,
    pub is_active: bool,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct PublicAdmissionDocumentItem {
    pub id: i64,
    pub document_type: String,
    pub file_url: String,
    pub verification_status: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct PublicAdmissionStatusHistoryItem {
    pub from_status: Option<String>,
    pub to_status: String,
    pub reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct PublicAdmissionStatusRow {
    pub id: i64,
    pub registration_number: String,
    pub academic_year_id: i64,
    pub admission_period_id: Option<i64>,
    pub full_name: String,
    pub admission_track: String,
    pub status: String,
    pub target_grade_level_id: Option<i16>,
    pub submitted_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PublicAdmissionStatusItem {
    pub id: i64,
    pub registration_number: String,
    pub academic_year_id: i64,
    pub admission_period_id: Option<i64>,
    pub full_name: String,
    pub admission_track: String,
    pub status: String,
    pub target_grade_level_id: Option<i16>,
    pub submitted_at: String,
    pub documents: Vec<PublicAdmissionDocumentItem>,
    pub status_history: Vec<PublicAdmissionStatusHistoryItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyDocumentRequest {
    pub verification_status: String,
    pub verified_by: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct VerifyDocumentResponse {
    pub id: i64,
    pub admission_id: i64,
    pub document_type: String,
    pub verification_status: String,
    pub verified_at: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TransferItem {
    pub id: i64,
    pub admission_id: Option<i64>,
    pub student_id: Option<i64>,
    pub origin_school_name: String,
    pub origin_nisn: Option<String>,
    pub target_academic_year_id: i64,
    pub target_grade_level_id: Option<i16>,
    pub target_class_room_id: Option<i64>,
    pub documents_verified: bool,
    pub status: String,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TransferDecisionRequest {
    pub status: String,
    pub documents_verified: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TeacherVacancyItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub subject_id: Option<i64>,
    pub grade_level_id: Option<i16>,
    pub position_title: String,
    pub employment_type: String,
    pub quota: i32,
    pub status: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TeacherApplicationItem {
    pub id: i64,
    pub vacancy_id: i64,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub education_level: Option<String>,
    pub major: Option<String>,
    pub years_experience: i16,
    pub status: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AcademicYearItem {
    pub id: i64,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub term_system: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAcademicYearRequest {
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub term_system: String,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AcademicTermItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub name: String,
    pub sequence_number: i16,
    pub is_final_term: bool,
    pub is_active: bool,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAcademicTermRequest {
    pub academic_year_id: i64,
    pub name: String,
    pub sequence_number: i16,
    pub is_final_term: Option<bool>,
    pub is_active: Option<bool>,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct GradeLevelItem {
    pub id: i16,
    pub level_order: i16,
    pub name: String,
    pub is_graduation_level: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateGradeLevelRequest {
    pub level_order: i16,
    pub name: String,
    pub is_graduation_level: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct SubjectItem {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub subject_group: Option<String>,
    pub minimum_passing_grade: f64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateSubjectRequest {
    pub code: String,
    pub name: String,
    pub subject_group: Option<String>,
    pub minimum_passing_grade: Option<f64>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct ClassRoomItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub grade_level_id: i16,
    pub homeroom_teacher_id: Option<i64>,
    pub name: String,
    pub specialization: Option<String>,
    pub capacity: i16,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateClassRoomRequest {
    pub academic_year_id: i64,
    pub grade_level_id: i16,
    pub homeroom_teacher_id: Option<i64>,
    pub name: String,
    pub specialization: Option<String>,
    pub capacity: Option<i16>,
    pub placement_criteria: Option<Value>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct ClassRoomAvailabilityItem {
    pub id: i64,
    pub name: String,
    pub grade_level_id: i16,
    pub capacity: i16,
    pub enrolled_count: i64,
    pub available_seats: i64,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TeacherItem {
    pub id: i64,
    pub user_id: Option<i64>,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub full_name: String,
    pub gender: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTeacherRequest {
    pub user_id: Option<i64>,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub full_name: String,
    pub gender: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TeachingAssignmentItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub class_room_id: i64,
    pub subject_id: i64,
    pub teacher_id: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTeachingAssignmentRequest {
    pub academic_year_id: i64,
    pub class_room_id: i64,
    pub subject_id: i64,
    pub teacher_id: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AutoAssignClassesRequest {
    pub academic_year_id: i64,
    pub grade_level_id: i16,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AutoAssignClassesResponse {
    pub assigned_count: usize,
    pub skipped_count: usize,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AcademicYearRolloverRequest {
    pub target_academic_year_id: i64,
    pub academic_term_id: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AcademicYearRolloverResponse {
    pub promoted_count: i64,
    pub retained_count: i64,
    pub graduated_count: i64,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct GradeComponentItem {
    pub id: i64,
    pub academic_term_id: i64,
    pub teaching_assignment_id: i64,
    pub name: String,
    pub weight_percentage: f64,
    pub max_score: f64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateGradeComponentRequest {
    pub academic_term_id: i64,
    pub teaching_assignment_id: i64,
    pub name: String,
    pub weight_percentage: f64,
    pub max_score: Option<f64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpsertStudentGradeRequest {
    pub grade_component_id: i64,
    pub student_enrollment_id: i64,
    pub score: f64,
    pub teacher_notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct StudentGradeItem {
    pub id: i64,
    pub grade_component_id: i64,
    pub student_enrollment_id: i64,
    pub score: f64,
    pub teacher_notes: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CalculateSubjectSummariesRequest {
    pub academic_term_id: i64,
    pub teaching_assignment_id: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CalculateCountResponse {
    pub processed_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateReportAttendanceRequest {
    pub attendance_sick: i16,
    pub attendance_permit: i16,
    pub attendance_absent: i16,
    pub homeroom_notes: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CalculateTermReportsRequest {
    pub academic_term_id: i64,
    pub class_room_id: i64,
}

pub async fn list_admissions(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<AdmissionSummaryItem>, String> {
    sqlx::query_as::<_, AdmissionSummaryItem>(
        r#"
        SELECT
            id, registration_number, academic_year_id, full_name,
            gender::text AS gender, admission_track, status,
            target_grade_level_id, target_class_room_id,
            submitted_at::text AS submitted_at
        FROM academic_schema.admissions
        WHERE ($1::bigint IS NULL OR academic_year_id = $1)
          AND ($2::text IS NULL OR status = UPPER($2))
        ORDER BY id DESC
        "#,
    )
    .bind(academic_year_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn get_admission_detail(
    pool: &Pool<Postgres>,
    id: i64,
) -> Result<AdmissionSummaryItem, String> {
    sqlx::query_as::<_, AdmissionSummaryItem>(
        r#"
        SELECT
            id, registration_number, academic_year_id, full_name,
            gender::text AS gender, admission_track, status,
            target_grade_level_id, target_class_room_id,
            submitted_at::text AS submitted_at
        FROM academic_schema.admissions
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Admission not found".to_string())
}

pub async fn list_admission_periods(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<AdmissionPeriodItem>, String> {
    sqlx::query_as::<_, AdmissionPeriodItem>(
        r#"
        SELECT
            id, academic_year_id, name, grade_level_id, admission_type,
            registration_start_at::text AS registration_start_at,
            registration_end_at::text AS registration_end_at,
            is_active
        FROM academic_schema.admission_periods
        WHERE ($1::bigint IS NULL OR academic_year_id = $1)
        ORDER BY id DESC
        "#,
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_admission_quotas(
    pool: &Pool<Postgres>,
    admission_period_id: i64,
) -> Result<Vec<AdmissionQuotaItem>, String> {
    sqlx::query_as::<_, AdmissionQuotaItem>(
        r#"
        SELECT
            id, admission_period_id, track, grade_level_id,
            quota_total, quota_used,
            GREATEST(quota_total - quota_used, 0) AS quota_remaining,
            is_active
        FROM academic_schema.admission_quotas
        WHERE admission_period_id = $1
        ORDER BY track ASC
        "#,
    )
    .bind(admission_period_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

/// List active PPDB admission periods for public applicants.
pub async fn list_active_admission_periods(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<AdmissionPeriodItem>, AppError> {
    sqlx::query_as::<_, AdmissionPeriodItem>(
        r#"
        SELECT
            id, academic_year_id, name, grade_level_id, admission_type,
            registration_start_at::text AS registration_start_at,
            registration_end_at::text AS registration_end_at,
            is_active
        FROM academic_schema.admission_periods
        WHERE is_active = TRUE
          AND ($1::bigint IS NULL OR academic_year_id = $1)
        ORDER BY id DESC
        "#,
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

/// List active PPDB admission quotas for a specific period.
pub async fn list_active_admission_quotas(
    pool: &Pool<Postgres>,
    admission_period_id: i64,
) -> Result<Vec<AdmissionQuotaItem>, AppError> {
    sqlx::query_as::<_, AdmissionQuotaItem>(
        r#"
        SELECT
            id, admission_period_id, track, grade_level_id,
            quota_total, quota_used,
            GREATEST(quota_total - quota_used, 0) AS quota_remaining,
            is_active
        FROM academic_schema.admission_quotas
        WHERE admission_period_id = $1
          AND is_active = TRUE
        ORDER BY track ASC
        "#,
    )
    .bind(admission_period_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

/// List active academic years for public PPDB forms.
pub async fn list_active_academic_years(
    pool: &Pool<Postgres>,
) -> Result<Vec<AcademicYearItem>, AppError> {
    sqlx::query_as::<_, AcademicYearItem>(
        r#"
        SELECT id, name, start_date::text AS start_date, end_date::text AS end_date, term_system, is_active
        FROM academic_schema.academic_years
        WHERE is_active = TRUE
        ORDER BY id DESC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

/// List grade levels for public PPDB registration forms.
pub async fn list_public_grade_levels(
    pool: &Pool<Postgres>,
) -> Result<Vec<GradeLevelItem>, AppError> {
    sqlx::query_as::<_, GradeLevelItem>(
        r#"
        SELECT id, level_order, name, is_graduation_level
        FROM academic_schema.grade_levels
        ORDER BY level_order ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))
}

/// Resolve admission ID by registration number for public document uploads.
pub async fn resolve_public_admission_id(
    pool: &Pool<Postgres>,
    registration_number: &str,
) -> Result<i64, AppError> {
    let reg_no = registration_number.trim().to_uppercase();
    if reg_no.is_empty() {
        return Err(AppError::bad_request("registration_number is required"));
    }

    sqlx::query_scalar::<_, i64>(
        "SELECT id FROM academic_schema.admissions WHERE UPPER(registration_number) = $1",
    )
    .bind(&reg_no)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Admission registration not found"))
}

/// Look up public PPDB admission status, documents, and timeline by registration number (omits sensitive PII).
pub async fn get_public_admission_status(
    pool: &Pool<Postgres>,
    registration_number: &str,
) -> Result<PublicAdmissionStatusItem, AppError> {
    let reg_no = registration_number.trim().to_uppercase();
    if reg_no.is_empty() {
        return Err(AppError::bad_request("registration_number is required"));
    }

    let row = sqlx::query_as::<_, PublicAdmissionStatusRow>(
        r#"
        SELECT
            id, registration_number, academic_year_id, admission_period_id,
            full_name, admission_track, status, target_grade_level_id,
            submitted_at::text AS submitted_at
        FROM academic_schema.admissions
        WHERE UPPER(registration_number) = $1
        "#,
    )
    .bind(&reg_no)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Admission registration not found"))?;

    let documents = sqlx::query_as::<_, PublicAdmissionDocumentItem>(
        r#"
        SELECT
            id, document_type, file_url, verification_status, notes,
            created_at::text AS created_at
        FROM academic_schema.admission_documents
        WHERE admission_id = $1
        ORDER BY id ASC
        "#,
    )
    .bind(row.id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    let status_history = sqlx::query_as::<_, PublicAdmissionStatusHistoryItem>(
        r#"
        SELECT
            from_status, to_status, reason,
            created_at::text AS created_at
        FROM academic_schema.admission_status_history
        WHERE admission_id = $1
        ORDER BY id ASC
        "#,
    )
    .bind(row.id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    Ok(PublicAdmissionStatusItem {
        id: row.id,
        registration_number: row.registration_number,
        academic_year_id: row.academic_year_id,
        admission_period_id: row.admission_period_id,
        full_name: row.full_name,
        admission_track: row.admission_track,
        status: row.status,
        target_grade_level_id: row.target_grade_level_id,
        submitted_at: row.submitted_at,
        documents,
        status_history,
    })
}

pub async fn verify_admission_document(
    pool: &Pool<Postgres>,
    id: i64,
    req: &VerifyDocumentRequest,
) -> Result<VerifyDocumentResponse, String> {
    sqlx::query_as::<_, VerifyDocumentResponse>(
        r#"
        UPDATE academic_schema.admission_documents
        SET
            verification_status = UPPER($2),
            verified_by = COALESCE($3, verified_by),
            verified_at = NOW(),
            notes = COALESCE($4, notes)
        WHERE id = $1
        RETURNING
            id, admission_id, document_type, verification_status,
            verified_at::text AS verified_at, notes
        "#,
    )
    .bind(id)
    .bind(req.verification_status.trim())
    .bind(req.verified_by)
    .bind(req.notes.as_deref())
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Admission document not found".to_string())
}

pub async fn list_transfers(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<TransferItem>, String> {
    sqlx::query_as::<_, TransferItem>(
        r#"
        SELECT
            id, admission_id, student_id, origin_school_name, origin_nisn,
            target_academic_year_id, target_grade_level_id, target_class_room_id,
            documents_verified, status, notes
        FROM academic_schema.student_transfers
        WHERE ($1::bigint IS NULL OR target_academic_year_id = $1)
          AND ($2::text IS NULL OR status = UPPER($2))
        ORDER BY id DESC
        "#,
    )
    .bind(academic_year_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn decide_transfer(
    pool: &Pool<Postgres>,
    id: i64,
    req: &TransferDecisionRequest,
) -> Result<TransferItem, String> {
    sqlx::query_as::<_, TransferItem>(
        r#"
        UPDATE academic_schema.student_transfers
        SET
            status = UPPER($2),
            documents_verified = COALESCE($3, documents_verified),
            notes = COALESCE($4, notes)
        WHERE id = $1
        RETURNING
            id, admission_id, student_id, origin_school_name, origin_nisn,
            target_academic_year_id, target_grade_level_id, target_class_room_id,
            documents_verified, status, notes
        "#,
    )
    .bind(id)
    .bind(req.status.trim())
    .bind(req.documents_verified)
    .bind(req.notes.as_deref())
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Transfer request not found".to_string())
}

pub async fn list_teacher_vacancies(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<TeacherVacancyItem>, String> {
    sqlx::query_as::<_, TeacherVacancyItem>(
        r#"
        SELECT
            id, academic_year_id, subject_id, grade_level_id,
            position_title, employment_type, quota, status
        FROM academic_schema.teacher_vacancies
        WHERE ($1::bigint IS NULL OR academic_year_id = $1)
          AND ($2::text IS NULL OR status = UPPER($2))
        ORDER BY id DESC
        "#,
    )
    .bind(academic_year_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_teacher_applications(
    pool: &Pool<Postgres>,
    vacancy_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<TeacherApplicationItem>, String> {
    sqlx::query_as::<_, TeacherApplicationItem>(
        r#"
        SELECT
            id, vacancy_id, full_name, email, phone,
            education_level, major, years_experience, status
        FROM academic_schema.teacher_applications
        WHERE ($1::bigint IS NULL OR vacancy_id = $1)
          AND ($2::text IS NULL OR status = UPPER($2))
        ORDER BY id DESC
        "#,
    )
    .bind(vacancy_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_academic_years(pool: &Pool<Postgres>) -> Result<Vec<AcademicYearItem>, String> {
    sqlx::query_as::<_, AcademicYearItem>(
        r#"
        SELECT
            id, name, start_date::text AS start_date, end_date::text AS end_date,
            term_system, is_active
        FROM academic_schema.academic_years
        ORDER BY start_date DESC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_academic_year(
    pool: &Pool<Postgres>,
    req: &CreateAcademicYearRequest,
) -> Result<AcademicYearItem, String> {
    sqlx::query_as::<_, AcademicYearItem>(
        r#"
        INSERT INTO academic_schema.academic_years (name, start_date, end_date, term_system, is_active)
        VALUES ($1, $2::date, $3::date, UPPER($4), COALESCE($5, FALSE))
        RETURNING
            id, name, start_date::text AS start_date, end_date::text AS end_date,
            term_system, is_active
        "#,
    )
    .bind(req.name.trim())
    .bind(req.start_date.trim())
    .bind(req.end_date.trim())
    .bind(req.term_system.trim())
    .bind(req.is_active)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_academic_terms(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<AcademicTermItem>, String> {
    sqlx::query_as::<_, AcademicTermItem>(
        r#"
        SELECT
            id, academic_year_id, name, sequence_number, is_final_term, is_active,
            start_date::text AS start_date, end_date::text AS end_date
        FROM academic_schema.academic_terms
        WHERE ($1::bigint IS NULL OR academic_year_id = $1)
        ORDER BY sequence_number ASC
        "#,
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_academic_term(
    pool: &Pool<Postgres>,
    req: &CreateAcademicTermRequest,
) -> Result<AcademicTermItem, String> {
    sqlx::query_as::<_, AcademicTermItem>(
        r#"
        INSERT INTO academic_schema.academic_terms (
            academic_year_id, name, sequence_number, is_final_term, is_active, start_date, end_date
        )
        VALUES ($1, $2, $3, COALESCE($4, FALSE), COALESCE($5, FALSE), $6::date, $7::date)
        RETURNING
            id, academic_year_id, name, sequence_number, is_final_term, is_active,
            start_date::text AS start_date, end_date::text AS end_date
        "#,
    )
    .bind(req.academic_year_id)
    .bind(req.name.trim())
    .bind(req.sequence_number)
    .bind(req.is_final_term)
    .bind(req.is_active)
    .bind(req.start_date.trim())
    .bind(req.end_date.trim())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_grade_levels(pool: &Pool<Postgres>) -> Result<Vec<GradeLevelItem>, String> {
    sqlx::query_as::<_, GradeLevelItem>(
        r#"
        SELECT id, level_order, name, is_graduation_level
        FROM academic_schema.grade_levels
        ORDER BY level_order ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_grade_level(
    pool: &Pool<Postgres>,
    req: &CreateGradeLevelRequest,
) -> Result<GradeLevelItem, String> {
    sqlx::query_as::<_, GradeLevelItem>(
        r#"
        INSERT INTO academic_schema.grade_levels (level_order, name, is_graduation_level)
        VALUES ($1, $2, COALESCE($3, FALSE))
        RETURNING id, level_order, name, is_graduation_level
        "#,
    )
    .bind(req.level_order)
    .bind(req.name.trim())
    .bind(req.is_graduation_level)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_subjects(pool: &Pool<Postgres>) -> Result<Vec<SubjectItem>, String> {
    sqlx::query_as::<_, SubjectItem>(
        r#"
        SELECT
            id, code, name, subject_group,
            minimum_passing_grade::double precision AS minimum_passing_grade
        FROM academic_schema.subjects
        ORDER BY code ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_subject(
    pool: &Pool<Postgres>,
    req: &CreateSubjectRequest,
) -> Result<SubjectItem, String> {
    sqlx::query_as::<_, SubjectItem>(
        r#"
        INSERT INTO academic_schema.subjects (code, name, subject_group, minimum_passing_grade)
        VALUES ($1, $2, $3, COALESCE($4, 75.00))
        RETURNING
            id, code, name, subject_group,
            minimum_passing_grade::double precision AS minimum_passing_grade
        "#,
    )
    .bind(req.code.trim())
    .bind(req.name.trim())
    .bind(req.subject_group.as_deref())
    .bind(req.minimum_passing_grade)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_class_rooms(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<ClassRoomItem>, String> {
    sqlx::query_as::<_, ClassRoomItem>(
        r#"
        SELECT
            id, academic_year_id, grade_level_id, homeroom_teacher_id,
            name, specialization, capacity
        FROM academic_schema.class_rooms
        WHERE ($1::bigint IS NULL OR academic_year_id = $1)
        ORDER BY name ASC
        "#,
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_class_room(
    pool: &Pool<Postgres>,
    req: &CreateClassRoomRequest,
) -> Result<ClassRoomItem, String> {
    sqlx::query_as::<_, ClassRoomItem>(
        r#"
        INSERT INTO academic_schema.class_rooms (
            academic_year_id, grade_level_id, homeroom_teacher_id,
            name, specialization, capacity, placement_criteria
        )
        VALUES ($1, $2, $3, $4, $5, COALESCE($6, 32), COALESCE($7, '{}'::jsonb))
        RETURNING
            id, academic_year_id, grade_level_id, homeroom_teacher_id,
            name, specialization, capacity
        "#,
    )
    .bind(req.academic_year_id)
    .bind(req.grade_level_id)
    .bind(req.homeroom_teacher_id)
    .bind(req.name.trim())
    .bind(req.specialization.as_deref())
    .bind(req.capacity)
    .bind(&req.placement_criteria)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn get_classroom_availability(
    pool: &Pool<Postgres>,
    academic_year_id: i64,
    grade_level_id: Option<i16>,
) -> Result<Vec<ClassRoomAvailabilityItem>, String> {
    sqlx::query_as::<_, ClassRoomAvailabilityItem>(
        r#"
        SELECT
            c.id,
            c.name,
            c.grade_level_id,
            c.capacity,
            COUNT(e.id) AS enrolled_count,
            GREATEST(c.capacity::bigint - COUNT(e.id), 0) AS available_seats
        FROM academic_schema.class_rooms c
        LEFT JOIN academic_schema.student_class_enrollments e
            ON e.class_room_id = c.id AND e.academic_year_id = c.academic_year_id
        WHERE c.academic_year_id = $1
          AND ($2::smallint IS NULL OR c.grade_level_id = $2)
        GROUP BY c.id
        ORDER BY c.name ASC
        "#,
    )
    .bind(academic_year_id)
    .bind(grade_level_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_teachers(pool: &Pool<Postgres>) -> Result<Vec<TeacherItem>, String> {
    sqlx::query_as::<_, TeacherItem>(
        r#"
        SELECT
            id, user_id, nip, nuptk, full_name, gender::text AS gender,
            email, phone, is_active
        FROM academic_schema.teachers
        ORDER BY full_name ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_teacher(
    pool: &Pool<Postgres>,
    req: &CreateTeacherRequest,
) -> Result<TeacherItem, String> {
    sqlx::query_as::<_, TeacherItem>(
        r#"
        INSERT INTO academic_schema.teachers (user_id, nip, nuptk, full_name, gender, email, phone)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING
            id, user_id, nip, nuptk, full_name, gender::text AS gender,
            email, phone, is_active
        "#,
    )
    .bind(req.user_id)
    .bind(req.nip.as_deref())
    .bind(req.nuptk.as_deref())
    .bind(req.full_name.trim())
    .bind(req.gender.as_deref())
    .bind(req.email.as_deref())
    .bind(req.phone.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn list_teaching_assignments(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<TeachingAssignmentItem>, String> {
    sqlx::query_as::<_, TeachingAssignmentItem>(
        r#"
        SELECT id, academic_year_id, class_room_id, subject_id, teacher_id
        FROM academic_schema.teaching_assignments
        WHERE ($1::bigint IS NULL OR academic_year_id = $1)
        ORDER BY id DESC
        "#,
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_teaching_assignment(
    pool: &Pool<Postgres>,
    req: &CreateTeachingAssignmentRequest,
) -> Result<TeachingAssignmentItem, String> {
    sqlx::query_as::<_, TeachingAssignmentItem>(
        r#"
        INSERT INTO academic_schema.teaching_assignments (
            academic_year_id, class_room_id, subject_id, teacher_id
        )
        VALUES ($1, $2, $3, $4)
        RETURNING id, academic_year_id, class_room_id, subject_id, teacher_id
        "#,
    )
    .bind(req.academic_year_id)
    .bind(req.class_room_id)
    .bind(req.subject_id)
    .bind(req.teacher_id)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn auto_assign_classes(
    pool: &Pool<Postgres>,
    req: &AutoAssignClassesRequest,
) -> Result<AutoAssignClassesResponse, String> {
    #[derive(sqlx::FromRow)]
    struct UnassignedStudent {
        id: i64,
        is_twin: bool,
        sibling_group_id: Option<String>,
    }

    let rooms =
        get_classroom_availability(pool, req.academic_year_id, Some(req.grade_level_id)).await?;
    if rooms.is_empty() {
        return Err(
            "No classrooms available for the given academic year and grade level".to_string(),
        );
    }

    let students = sqlx::query_as::<_, UnassignedStudent>(
        r#"
        SELECT s.id, s.is_twin, s.sibling_group_id
        FROM academic_schema.students s
        WHERE s.current_status = 'ACTIVE'
          AND NOT EXISTS (
              SELECT 1 FROM academic_schema.student_class_enrollments e
              WHERE e.student_id = s.id AND e.academic_year_id = $1
          )
        ORDER BY s.gender, s.religion, s.id
        "#,
    )
    .bind(req.academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut seats: Vec<(i64, i64)> = rooms
        .into_iter()
        .map(|r| (r.id, r.available_seats))
        .collect();
    let mut assigned_count = 0usize;
    let mut skipped_count = 0usize;
    let mut twin_rooms: std::collections::HashMap<String, Vec<i64>> =
        std::collections::HashMap::new();

    for (idx, student) in students.iter().enumerate() {
        let mut chosen_idx: Option<usize> = None;
        for offset in 0..seats.len() {
            let candidate = (idx + offset) % seats.len();
            if seats[candidate].1 <= 0 {
                continue;
            }
            if student.is_twin
                && let Some(ref group) = student.sibling_group_id
                && twin_rooms
                    .get(group)
                    .is_some_and(|used| used.contains(&seats[candidate].0))
            {
                continue;
            }
            chosen_idx = Some(candidate);
            break;
        }

        let Some(ci) = chosen_idx else {
            skipped_count += 1;
            continue;
        };

        let room_id = seats[ci].0;
        sqlx::query(
            r#"
            INSERT INTO academic_schema.student_class_enrollments (
                student_id, class_room_id, academic_year_id, placement_method
            )
            VALUES ($1, $2, $3, 'AUTO_CRITERIA')
            ON CONFLICT (student_id, academic_year_id) DO NOTHING
            "#,
        )
        .bind(student.id)
        .bind(room_id)
        .bind(req.academic_year_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

        seats[ci].1 -= 1;
        assigned_count += 1;
        if student.is_twin
            && let Some(ref group) = student.sibling_group_id
        {
            twin_rooms.entry(group.clone()).or_default().push(room_id);
        }
    }

    Ok(AutoAssignClassesResponse {
        assigned_count,
        skipped_count,
    })
}

pub async fn rollover_academic_year(
    pool: &Pool<Postgres>,
    source_academic_year_id: i64,
    req: &AcademicYearRolloverRequest,
) -> Result<AcademicYearRolloverResponse, String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let graduated = sqlx::query(
        r#"
        UPDATE academic_schema.students s
        SET
            current_status = 'GRADUATED',
            graduation_year_id = $1,
            graduated_at = CURRENT_DATE,
            certificate_number = COALESCE(s.certificate_number, 'SKL-' || s.id::text || '-' || $1::text)
        FROM academic_schema.student_class_enrollments e
        JOIN academic_schema.student_term_reports r ON r.student_enrollment_id = e.id
        WHERE e.student_id = s.id
          AND e.academic_year_id = $1
          AND r.academic_term_id = $2
          AND r.final_decision = 'GRADUATED'
        "#,
    )
    .bind(source_academic_year_id)
    .bind(req.academic_term_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    let promoted: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM academic_schema.student_term_reports r
        JOIN academic_schema.student_class_enrollments e ON e.id = r.student_enrollment_id
        WHERE e.academic_year_id = $1
          AND r.academic_term_id = $2
          AND r.final_decision = 'PROMOTED'
        "#,
    )
    .bind(source_academic_year_id)
    .bind(req.academic_term_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    let retained: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM academic_schema.student_term_reports r
        JOIN academic_schema.student_class_enrollments e ON e.id = r.student_enrollment_id
        WHERE e.academic_year_id = $1
          AND r.academic_term_id = $2
          AND r.final_decision = 'RETAINED'
        "#,
    )
    .bind(source_academic_year_id)
    .bind(req.academic_term_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    let _ = req.target_academic_year_id;
    tx.commit().await.map_err(|e| e.to_string())?;

    Ok(AcademicYearRolloverResponse {
        promoted_count: promoted.0,
        retained_count: retained.0,
        graduated_count: graduated.rows_affected() as i64,
    })
}

pub async fn list_grade_components(
    pool: &Pool<Postgres>,
    academic_term_id: Option<i64>,
    teaching_assignment_id: Option<i64>,
) -> Result<Vec<GradeComponentItem>, String> {
    sqlx::query_as::<_, GradeComponentItem>(
        r#"
        SELECT
            id, academic_term_id, teaching_assignment_id, name,
            weight_percentage::double precision AS weight_percentage,
            max_score::double precision AS max_score
        FROM academic_schema.grade_components
        WHERE ($1::bigint IS NULL OR academic_term_id = $1)
          AND ($2::bigint IS NULL OR teaching_assignment_id = $2)
        ORDER BY id ASC
        "#,
    )
    .bind(academic_term_id)
    .bind(teaching_assignment_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_grade_component(
    pool: &Pool<Postgres>,
    req: &CreateGradeComponentRequest,
) -> Result<GradeComponentItem, String> {
    sqlx::query_as::<_, GradeComponentItem>(
        r#"
        INSERT INTO academic_schema.grade_components (
            academic_term_id, teaching_assignment_id, name, weight_percentage, max_score
        )
        VALUES ($1, $2, $3, $4, COALESCE($5, 100.00))
        RETURNING
            id, academic_term_id, teaching_assignment_id, name,
            weight_percentage::double precision AS weight_percentage,
            max_score::double precision AS max_score
        "#,
    )
    .bind(req.academic_term_id)
    .bind(req.teaching_assignment_id)
    .bind(req.name.trim())
    .bind(req.weight_percentage)
    .bind(req.max_score)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn upsert_student_grade(
    pool: &Pool<Postgres>,
    req: &UpsertStudentGradeRequest,
) -> Result<StudentGradeItem, String> {
    sqlx::query_as::<_, StudentGradeItem>(
        r#"
        INSERT INTO academic_schema.student_grades (
            grade_component_id, student_enrollment_id, score, teacher_notes
        )
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (grade_component_id, student_enrollment_id)
        DO UPDATE SET score = EXCLUDED.score, teacher_notes = EXCLUDED.teacher_notes, updated_at = NOW()
        RETURNING
            id, grade_component_id, student_enrollment_id,
            score::double precision AS score, teacher_notes
        "#,
    )
    .bind(req.grade_component_id)
    .bind(req.student_enrollment_id)
    .bind(req.score)
    .bind(req.teacher_notes.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn calculate_subject_summaries(
    pool: &Pool<Postgres>,
    req: &CalculateSubjectSummariesRequest,
) -> Result<CalculateCountResponse, String> {
    let res = sqlx::query(
        r#"
        INSERT INTO academic_schema.subject_term_summaries (
            academic_term_id, teaching_assignment_id, student_enrollment_id,
            final_score, predicate, is_passed
        )
        SELECT
            $1,
            $2,
            sg.student_enrollment_id,
            ROUND(SUM(sg.score * gc.weight_percentage / 100.0), 2) AS final_score,
            CASE
                WHEN SUM(sg.score * gc.weight_percentage / 100.0) >= 90 THEN 'A'
                WHEN SUM(sg.score * gc.weight_percentage / 100.0) >= 80 THEN 'B'
                WHEN SUM(sg.score * gc.weight_percentage / 100.0) >= 70 THEN 'C'
                ELSE 'D'
            END AS predicate,
            SUM(sg.score * gc.weight_percentage / 100.0) >= s.minimum_passing_grade AS is_passed
        FROM academic_schema.student_grades sg
        JOIN academic_schema.grade_components gc ON gc.id = sg.grade_component_id
        JOIN academic_schema.teaching_assignments ta ON ta.id = gc.teaching_assignment_id
        JOIN academic_schema.subjects s ON s.id = ta.subject_id
        WHERE gc.academic_term_id = $1 AND gc.teaching_assignment_id = $2
        GROUP BY sg.student_enrollment_id, s.minimum_passing_grade
        ON CONFLICT (academic_term_id, teaching_assignment_id, student_enrollment_id)
        DO UPDATE SET
            final_score = EXCLUDED.final_score,
            predicate = EXCLUDED.predicate,
            is_passed = EXCLUDED.is_passed,
            updated_at = NOW()
        "#,
    )
    .bind(req.academic_term_id)
    .bind(req.teaching_assignment_id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(CalculateCountResponse {
        processed_count: res.rows_affected() as i64,
    })
}

pub async fn update_report_attendance(
    pool: &Pool<Postgres>,
    id: i64,
    req: &UpdateReportAttendanceRequest,
) -> Result<(), String> {
    let res = sqlx::query(
        r#"
        UPDATE academic_schema.student_term_reports
        SET
            attendance_sick = $2,
            attendance_permit = $3,
            attendance_absent = $4,
            homeroom_notes = COALESCE($5, homeroom_notes)
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(req.attendance_sick)
    .bind(req.attendance_permit)
    .bind(req.attendance_absent)
    .bind(req.homeroom_notes.as_deref())
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    if res.rows_affected() == 0 {
        return Err("Term report not found".to_string());
    }
    Ok(())
}

pub async fn calculate_term_reports(
    pool: &Pool<Postgres>,
    req: &CalculateTermReportsRequest,
) -> Result<CalculateCountResponse, String> {
    let res = sqlx::query(
        r#"
        WITH averages AS (
            SELECT
                e.id AS student_enrollment_id,
                ROUND(AVG(sts.final_score), 2) AS avg_score
            FROM academic_schema.student_class_enrollments e
            JOIN academic_schema.subject_term_summaries sts
                ON sts.student_enrollment_id = e.id AND sts.academic_term_id = $1
            WHERE e.class_room_id = $2
            GROUP BY e.id
        ),
        ranked AS (
            SELECT
                student_enrollment_id,
                avg_score,
                RANK() OVER (ORDER BY avg_score DESC)::smallint AS class_rank
            FROM averages
        )
        INSERT INTO academic_schema.student_term_reports (
            academic_term_id, student_enrollment_id, average_score, class_rank
        )
        SELECT $1, student_enrollment_id, avg_score, class_rank
        FROM ranked
        ON CONFLICT (academic_term_id, student_enrollment_id)
        DO UPDATE SET
            average_score = EXCLUDED.average_score,
            class_rank = EXCLUDED.class_rank,
            updated_at = NOW()
        "#,
    )
    .bind(req.academic_term_id)
    .bind(req.class_room_id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(CalculateCountResponse {
        processed_count: res.rows_affected() as i64,
    })
}
