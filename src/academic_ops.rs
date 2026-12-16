/// Extended Academic Operations for academic_schema:
/// - List/Detail GET endpoints & document/transfer verification
/// - Master data CRUD & classroom seat availability
/// - Auto class placement (AUTO_CRITERIA) & year-end roll-over
/// - Grade components, student grades, subject summaries & term report calculations
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{Pool, Postgres};
use utoipa::ToSchema;

fn db_err(e: sqlx::Error) -> String {
    crate::tr!("academic.query_error", error = e.to_string())
}

// ============================================================================
// 1. LIST / DETAIL & VERIFICATION (PPDB, TRANSFERS, TEACHER RECRUITMENT)
// ============================================================================

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionPeriodItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub name: String,
    pub grade_level_id: Option<i16>,
    pub admission_type: String,
    pub registration_start_at: String,
    pub registration_end_at: String,
    pub enrollment_deadline_at: Option<String>,
    pub is_active: bool,
}

pub async fn list_admission_periods(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<AdmissionPeriodItem>, String> {
    sqlx::query_as::<_, AdmissionPeriodItem>(
        "SELECT id, academic_year_id, name, grade_level_id, admission_type,
                registration_start_at::TEXT AS registration_start_at,
                registration_end_at::TEXT AS registration_end_at,
                enrollment_deadline_at::TEXT AS enrollment_deadline_at,
                is_active
         FROM academic_schema.admission_periods
         WHERE ($1::BIGINT IS NULL OR academic_year_id = $1)
         ORDER BY id DESC",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionQuotaItem {
    pub id: i64,
    pub admission_period_id: i64,
    pub track: String,
    pub grade_level_id: Option<i16>,
    pub quota_total: i32,
    pub quota_used: i32,
    pub remaining: i32,
    pub is_active: bool,
}

pub async fn list_admission_quotas(
    pool: &Pool<Postgres>,
    period_id: i64,
) -> Result<Vec<AdmissionQuotaItem>, String> {
    sqlx::query_as::<_, AdmissionQuotaItem>(
        "SELECT id, admission_period_id, track, grade_level_id, quota_total, quota_used,
                GREATEST(quota_total - quota_used, 0) AS remaining, is_active
         FROM academic_schema.admission_quotas
         WHERE admission_period_id = $1
         ORDER BY track, grade_level_id NULLS FIRST",
    )
    .bind(period_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionSummaryItem {
    pub id: i64,
    pub registration_number: String,
    pub academic_year_id: i64,
    pub admission_period_id: Option<i64>,
    pub target_grade_level_id: Option<i16>,
    pub full_name: String,
    pub gender: String,
    pub admission_track: String,
    pub nisn: Option<String>,
    pub status: String,
    pub decision_reason: Option<String>,
    pub created_at: String,
}

pub async fn list_admissions(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<AdmissionSummaryItem>, String> {
    sqlx::query_as::<_, AdmissionSummaryItem>(
        "SELECT id, registration_number, academic_year_id, admission_period_id, target_grade_level_id,
                full_name, gender, admission_track, nisn, status, decision_reason,
                created_at::TEXT AS created_at
         FROM academic_schema.admissions
         WHERE ($1::BIGINT IS NULL OR academic_year_id = $1)
           AND ($2::TEXT IS NULL OR status = $2)
         ORDER BY id DESC",
    )
    .bind(academic_year_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn get_admission_detail(
    pool: &Pool<Postgres>,
    admission_id: i64,
) -> Result<AdmissionSummaryItem, String> {
    sqlx::query_as::<_, AdmissionSummaryItem>(
        "SELECT id, registration_number, academic_year_id, admission_period_id, target_grade_level_id,
                full_name, gender, admission_track, nisn, status, decision_reason,
                created_at::TEXT AS created_at
         FROM academic_schema.admissions
         WHERE id = $1",
    )
    .bind(admission_id)
    .fetch_optional(pool)
    .await
    .map_err(db_err)?
    .ok_or_else(|| "Admission not found".to_string())
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VerifyDocumentRequest {
    pub verification_status: String, // VERIFIED | REJECTED
    pub notes: Option<String>,
    pub verified_by: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VerifyDocumentResponse {
    pub id: i64,
    pub verification_status: String,
}

pub async fn verify_admission_document(
    pool: &Pool<Postgres>,
    doc_id: i64,
    req: &VerifyDocumentRequest,
) -> Result<VerifyDocumentResponse, String> {
    let row = sqlx::query_as::<_, (i64, String)>(
        "UPDATE academic_schema.admission_documents
         SET verification_status = $2, notes = COALESCE($3, notes),
             verified_by = $4, verified_at = NOW(), updated_by = $4, updated_at = NOW()
         WHERE id = $1
         RETURNING id, verification_status",
    )
    .bind(doc_id)
    .bind(&req.verification_status)
    .bind(&req.notes)
    .bind(req.verified_by)
    .fetch_optional(pool)
    .await
    .map_err(db_err)?
    .ok_or_else(|| "Admission document not found".to_string())?;

    Ok(VerifyDocumentResponse {
        id: row.0,
        verification_status: row.1,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct TransferItem {
    pub id: i64,
    pub admission_id: Option<i64>,
    pub student_id: Option<i64>,
    pub origin_school_name: String,
    pub origin_nisn: Option<String>,
    pub target_academic_year_id: i64,
    pub target_academic_term_id: Option<i64>,
    pub target_grade_level_id: Option<i16>,
    pub target_class_room_id: Option<i64>,
    pub documents_verified: bool,
    pub status: String,
    pub notes: Option<String>,
}

pub async fn list_transfers(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<TransferItem>, String> {
    sqlx::query_as::<_, TransferItem>(
        "SELECT id, admission_id, student_id, origin_school_name, origin_nisn,
                target_academic_year_id, target_academic_term_id, target_grade_level_id,
                target_class_room_id, documents_verified, status, notes
         FROM academic_schema.student_transfers
         WHERE ($1::BIGINT IS NULL OR target_academic_year_id = $1)
           AND ($2::TEXT IS NULL OR status = $2)
         ORDER BY id DESC",
    )
    .bind(academic_year_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TransferDecisionRequest {
    pub status: String, // VERIFIED | ACCEPTED | REJECTED | ENROLLED
    pub target_class_room_id: Option<i64>,
    pub documents_verified: Option<bool>,
    pub notes: Option<String>,
    pub actor_user_id: Option<i64>,
}

pub async fn decide_transfer(
    pool: &Pool<Postgres>,
    transfer_id: i64,
    req: &TransferDecisionRequest,
) -> Result<TransferItem, String> {
    sqlx::query_as::<_, TransferItem>(
        "UPDATE academic_schema.student_transfers
         SET status = $2,
             target_class_room_id = COALESCE($3, target_class_room_id),
             documents_verified = COALESCE($4, documents_verified),
             notes = COALESCE($5, notes),
             updated_by = $6,
             updated_at = NOW()
         WHERE id = $1
         RETURNING id, admission_id, student_id, origin_school_name, origin_nisn,
                   target_academic_year_id, target_academic_term_id, target_grade_level_id,
                   target_class_room_id, documents_verified, status, notes",
    )
    .bind(transfer_id)
    .bind(&req.status)
    .bind(req.target_class_room_id)
    .bind(req.documents_verified)
    .bind(&req.notes)
    .bind(req.actor_user_id)
    .fetch_optional(pool)
    .await
    .map_err(db_err)?
    .ok_or_else(|| "Student transfer not found".to_string())
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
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

pub async fn list_teacher_vacancies(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<TeacherVacancyItem>, String> {
    sqlx::query_as::<_, TeacherVacancyItem>(
        "SELECT id, academic_year_id, subject_id, grade_level_id, position_title,
                employment_type, quota, status
         FROM academic_schema.teacher_vacancies
         WHERE ($1::BIGINT IS NULL OR academic_year_id = $1)
           AND ($2::TEXT IS NULL OR status = $2)
         ORDER BY id DESC",
    )
    .bind(academic_year_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct TeacherApplicationItem {
    pub id: i64,
    pub vacancy_id: i64,
    pub applicant_user_id: Option<i64>,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub education_level: Option<String>,
    pub major: Option<String>,
    pub years_experience: i16,
    pub status: String,
    pub notes: Option<String>,
}

pub async fn list_teacher_applications(
    pool: &Pool<Postgres>,
    vacancy_id: Option<i64>,
    status: Option<&str>,
) -> Result<Vec<TeacherApplicationItem>, String> {
    sqlx::query_as::<_, TeacherApplicationItem>(
        "SELECT id, vacancy_id, applicant_user_id, full_name, email, phone,
                education_level, major, years_experience, status, notes
         FROM academic_schema.teacher_applications
         WHERE ($1::BIGINT IS NULL OR vacancy_id = $1)
           AND ($2::TEXT IS NULL OR status = $2)
         ORDER BY id DESC",
    )
    .bind(vacancy_id)
    .bind(status)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

// ============================================================================
// 2. MASTER DATA & CLASSROOM SEAT AVAILABILITY
// ============================================================================

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct AcademicYearItem {
    pub id: i64,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub term_system: String,
    pub is_active: bool,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateAcademicYearRequest {
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub term_system: String, // SEMESTER | CATURWULAN
    pub is_active: bool,
}

pub async fn list_academic_years(pool: &Pool<Postgres>) -> Result<Vec<AcademicYearItem>, String> {
    sqlx::query_as::<_, AcademicYearItem>(
        "SELECT id, name, start_date::TEXT AS start_date, end_date::TEXT AS end_date,
                term_system, is_active
         FROM academic_schema.academic_years
         ORDER BY start_date DESC",
    )
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_academic_year(
    pool: &Pool<Postgres>,
    req: &CreateAcademicYearRequest,
) -> Result<AcademicYearItem, String> {
    sqlx::query_as::<_, AcademicYearItem>(
        "INSERT INTO academic_schema.academic_years (name, start_date, end_date, term_system, is_active)
         VALUES ($1, $2::DATE, $3::DATE, $4, $5)
         RETURNING id, name, start_date::TEXT AS start_date, end_date::TEXT AS end_date, term_system, is_active",
    )
    .bind(&req.name)
    .bind(&req.start_date)
    .bind(&req.end_date)
    .bind(&req.term_system)
    .bind(req.is_active)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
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

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateAcademicTermRequest {
    pub academic_year_id: i64,
    pub name: String,
    pub sequence_number: i16,
    pub is_final_term: bool,
    pub is_active: bool,
    pub start_date: String,
    pub end_date: String,
}

pub async fn list_academic_terms(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<AcademicTermItem>, String> {
    sqlx::query_as::<_, AcademicTermItem>(
        "SELECT id, academic_year_id, name, sequence_number, is_final_term, is_active,
                start_date::TEXT AS start_date, end_date::TEXT AS end_date
         FROM academic_schema.academic_terms
         WHERE ($1::BIGINT IS NULL OR academic_year_id = $1)
         ORDER BY academic_year_id DESC, sequence_number",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_academic_term(
    pool: &Pool<Postgres>,
    req: &CreateAcademicTermRequest,
) -> Result<AcademicTermItem, String> {
    sqlx::query_as::<_, AcademicTermItem>(
        "INSERT INTO academic_schema.academic_terms
         (academic_year_id, name, sequence_number, is_final_term, is_active, start_date, end_date)
         VALUES ($1, $2, $3, $4, $5, $6::DATE, $7::DATE)
         RETURNING id, academic_year_id, name, sequence_number, is_final_term, is_active,
                   start_date::TEXT AS start_date, end_date::TEXT AS end_date",
    )
    .bind(req.academic_year_id)
    .bind(&req.name)
    .bind(req.sequence_number)
    .bind(req.is_final_term)
    .bind(req.is_active)
    .bind(&req.start_date)
    .bind(&req.end_date)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct GradeLevelItem {
    pub id: i16,
    pub level_order: i16,
    pub name: String,
    pub is_graduation_level: bool,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateGradeLevelRequest {
    pub level_order: i16,
    pub name: String,
    pub is_graduation_level: bool,
}

pub async fn list_grade_levels(pool: &Pool<Postgres>) -> Result<Vec<GradeLevelItem>, String> {
    sqlx::query_as::<_, GradeLevelItem>(
        "SELECT id, level_order, name, is_graduation_level
         FROM academic_schema.grade_levels
         ORDER BY level_order",
    )
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_grade_level(
    pool: &Pool<Postgres>,
    req: &CreateGradeLevelRequest,
) -> Result<GradeLevelItem, String> {
    sqlx::query_as::<_, GradeLevelItem>(
        "INSERT INTO academic_schema.grade_levels (level_order, name, is_graduation_level)
         VALUES ($1, $2, $3)
         RETURNING id, level_order, name, is_graduation_level",
    )
    .bind(req.level_order)
    .bind(&req.name)
    .bind(req.is_graduation_level)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct SubjectItem {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub subject_group: Option<String>,
    pub minimum_passing_grade: f64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateSubjectRequest {
    pub code: String,
    pub name: String,
    pub subject_group: Option<String>,
    pub minimum_passing_grade: f64,
}

pub async fn list_subjects(pool: &Pool<Postgres>) -> Result<Vec<SubjectItem>, String> {
    sqlx::query_as::<_, SubjectItem>(
        "SELECT id, code, name, subject_group,
                minimum_passing_grade::DOUBLE PRECISION AS minimum_passing_grade
         FROM academic_schema.subjects
         ORDER BY code",
    )
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_subject(
    pool: &Pool<Postgres>,
    req: &CreateSubjectRequest,
) -> Result<SubjectItem, String> {
    sqlx::query_as::<_, SubjectItem>(
        "INSERT INTO academic_schema.subjects (code, name, subject_group, minimum_passing_grade)
         VALUES ($1, $2, $3, $4)
         RETURNING id, code, name, subject_group,
                   minimum_passing_grade::DOUBLE PRECISION AS minimum_passing_grade",
    )
    .bind(&req.code)
    .bind(&req.name)
    .bind(&req.subject_group)
    .bind(req.minimum_passing_grade)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct ClassRoomItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub grade_level_id: i16,
    pub homeroom_teacher_id: Option<i64>,
    pub name: String,
    pub specialization: Option<String>,
    pub capacity: i16,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateClassRoomRequest {
    pub academic_year_id: i64,
    pub grade_level_id: i16,
    pub homeroom_teacher_id: Option<i64>,
    pub name: String,
    pub specialization: Option<String>,
    pub capacity: i16,
    pub placement_criteria: Option<serde_json::Value>,
}

pub async fn list_class_rooms(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<ClassRoomItem>, String> {
    sqlx::query_as::<_, ClassRoomItem>(
        "SELECT id, academic_year_id, grade_level_id, homeroom_teacher_id, name, specialization, capacity
         FROM academic_schema.class_rooms
         WHERE ($1::BIGINT IS NULL OR academic_year_id = $1)
         ORDER BY grade_level_id, name",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_class_room(
    pool: &Pool<Postgres>,
    req: &CreateClassRoomRequest,
) -> Result<ClassRoomItem, String> {
    sqlx::query_as::<_, ClassRoomItem>(
        "INSERT INTO academic_schema.class_rooms
         (academic_year_id, grade_level_id, homeroom_teacher_id, name, specialization, capacity, placement_criteria)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, academic_year_id, grade_level_id, homeroom_teacher_id, name, specialization, capacity",
    )
    .bind(req.academic_year_id)
    .bind(req.grade_level_id)
    .bind(req.homeroom_teacher_id)
    .bind(&req.name)
    .bind(&req.specialization)
    .bind(req.capacity)
    .bind(req.placement_criteria.clone().unwrap_or_else(|| json!({})))
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct ClassRoomAvailabilityItem {
    pub class_room_id: i64,
    pub name: String,
    pub grade_level_id: i16,
    pub capacity: i16,
    pub enrolled_count: i64,
    pub remaining_seats: i64,
}

pub async fn get_classroom_availability(
    pool: &Pool<Postgres>,
    academic_year_id: i64,
    grade_level_id: Option<i16>,
) -> Result<Vec<ClassRoomAvailabilityItem>, String> {
    sqlx::query_as::<_, ClassRoomAvailabilityItem>(
        "SELECT cr.id AS class_room_id, cr.name, cr.grade_level_id, cr.capacity,
                COUNT(sce.id) AS enrolled_count,
                GREATEST(cr.capacity::BIGINT - COUNT(sce.id), 0) AS remaining_seats
         FROM academic_schema.class_rooms cr
         LEFT JOIN academic_schema.student_class_enrollments sce
           ON sce.class_room_id = cr.id AND sce.academic_year_id = cr.academic_year_id
         WHERE cr.academic_year_id = $1
           AND ($2::SMALLINT IS NULL OR cr.grade_level_id = $2)
         GROUP BY cr.id
         ORDER BY cr.grade_level_id, cr.name",
    )
    .bind(academic_year_id)
    .bind(grade_level_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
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

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateTeacherRequest {
    pub user_id: Option<i64>,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub full_name: String,
    pub gender: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

pub async fn list_teachers(pool: &Pool<Postgres>) -> Result<Vec<TeacherItem>, String> {
    sqlx::query_as::<_, TeacherItem>(
        "SELECT id, user_id, nip, nuptk, full_name, gender, email, phone, is_active
         FROM academic_schema.teachers
         ORDER BY full_name",
    )
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_teacher(
    pool: &Pool<Postgres>,
    req: &CreateTeacherRequest,
) -> Result<TeacherItem, String> {
    sqlx::query_as::<_, TeacherItem>(
        "INSERT INTO academic_schema.teachers (user_id, nip, nuptk, full_name, gender, email, phone)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, user_id, nip, nuptk, full_name, gender, email, phone, is_active",
    )
    .bind(req.user_id)
    .bind(&req.nip)
    .bind(&req.nuptk)
    .bind(&req.full_name)
    .bind(&req.gender)
    .bind(&req.email)
    .bind(&req.phone)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct TeachingAssignmentItem {
    pub id: i64,
    pub academic_year_id: i64,
    pub class_room_id: i64,
    pub subject_id: i64,
    pub teacher_id: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateTeachingAssignmentRequest {
    pub academic_year_id: i64,
    pub class_room_id: i64,
    pub subject_id: i64,
    pub teacher_id: i64,
}

pub async fn list_teaching_assignments(
    pool: &Pool<Postgres>,
    academic_year_id: Option<i64>,
) -> Result<Vec<TeachingAssignmentItem>, String> {
    sqlx::query_as::<_, TeachingAssignmentItem>(
        "SELECT id, academic_year_id, class_room_id, subject_id, teacher_id
         FROM academic_schema.teaching_assignments
         WHERE ($1::BIGINT IS NULL OR academic_year_id = $1)
         ORDER BY id DESC",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_teaching_assignment(
    pool: &Pool<Postgres>,
    req: &CreateTeachingAssignmentRequest,
) -> Result<TeachingAssignmentItem, String> {
    sqlx::query_as::<_, TeachingAssignmentItem>(
        "INSERT INTO academic_schema.teaching_assignments
         (academic_year_id, class_room_id, subject_id, teacher_id)
         VALUES ($1, $2, $3, $4)
         RETURNING id, academic_year_id, class_room_id, subject_id, teacher_id",
    )
    .bind(req.academic_year_id)
    .bind(req.class_room_id)
    .bind(req.subject_id)
    .bind(req.teacher_id)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

// ============================================================================
// 3. AUTO CLASS PLACEMENT & YEAR-END ROLL-OVER
// ============================================================================

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AutoAssignClassesRequest {
    pub academic_year_id: i64,
    pub grade_level_id: i16,
    pub separate_twins: bool,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AutoAssignClassesResponse {
    pub assigned_count: usize,
    pub unplaced_count: usize,
}

pub async fn auto_assign_classes(
    pool: &Pool<Postgres>,
    req: &AutoAssignClassesRequest,
) -> Result<AutoAssignClassesResponse, String> {
    let mut tx = pool.begin().await.map_err(db_err)?;

    let mut rooms =
        get_classroom_availability(pool, req.academic_year_id, Some(req.grade_level_id)).await?;
    if rooms.is_empty() {
        return Err(
            "No classrooms configured for the target academic year and grade level".to_string(),
        );
    }

    // Fetch active students not yet enrolled in this academic year, ordered by gender & sibling group
    let unplaced = sqlx::query_as::<_, (i64, String, bool, Option<String>)>(
        "SELECT s.id, s.gender, s.is_twin, s.sibling_group_id
         FROM academic_schema.students s
         WHERE s.current_status = 'ACTIVE'
           AND NOT EXISTS (
               SELECT 1 FROM academic_schema.student_class_enrollments sce
               WHERE sce.student_id = s.id AND sce.academic_year_id = $1
           )
         ORDER BY s.is_twin DESC, s.gender, s.id",
    )
    .bind(req.academic_year_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(db_err)?;

    let mut assigned_count = 0usize;
    let mut unplaced_count = 0usize;
    let mut sibling_rooms: std::collections::HashMap<String, i64> =
        std::collections::HashMap::new();

    for (student_id, _gender, is_twin, sibling_group) in unplaced {
        // Choose room with most remaining seats (and avoid sibling room if separate_twins is true)
        let chosen_idx = rooms
            .iter()
            .enumerate()
            .filter(|(_, r)| r.remaining_seats > 0)
            .filter(|(_, r)| {
                if req.separate_twins && is_twin {
                    if let Some(group) = &sibling_group {
                        return sibling_rooms.get(group) != Some(&r.class_room_id);
                    }
                }
                true
            })
            .max_by_key(|(_, r)| r.remaining_seats)
            .map(|(idx, _)| idx)
            .or_else(|| {
                rooms
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.remaining_seats > 0)
                    .max_by_key(|(_, r)| r.remaining_seats)
                    .map(|(idx, _)| idx)
            });

        if let Some(idx) = chosen_idx {
            let class_room_id = rooms[idx].class_room_id;
            sqlx::query(
                "INSERT INTO academic_schema.student_class_enrollments
                 (student_id, class_room_id, academic_year_id, placement_method, placement_metadata)
                 VALUES ($1, $2, $3, 'AUTO_CRITERIA', $4)",
            )
            .bind(student_id)
            .bind(class_room_id)
            .bind(req.academic_year_id)
            .bind(json!({ "separate_twins": req.separate_twins }))
            .execute(&mut *tx)
            .await
            .map_err(db_err)?;

            rooms[idx].remaining_seats -= 1;
            if let Some(group) = sibling_group {
                sibling_rooms.insert(group, class_room_id);
            }
            assigned_count += 1;
        } else {
            unplaced_count += 1;
        }
    }

    tx.commit().await.map_err(db_err)?;
    Ok(AutoAssignClassesResponse {
        assigned_count,
        unplaced_count,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AcademicYearRolloverRequest {
    pub target_academic_year_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AcademicYearRolloverResponse {
    pub graduated_count: usize,
    pub promoted_count: usize,
    pub retained_count: usize,
}

pub async fn rollover_academic_year(
    pool: &Pool<Postgres>,
    source_academic_year_id: i64,
    req: &AcademicYearRolloverRequest,
) -> Result<AcademicYearRolloverResponse, String> {
    let mut tx = pool.begin().await.map_err(db_err)?;

    // Process final term reports for the source academic year
    let reports = sqlx::query_as::<_, (i64, String, Option<i16>, i64)>(
        "SELECT sce.student_id, str.final_decision, str.next_grade_level_id, sce.class_room_id
         FROM academic_schema.student_term_reports str
         JOIN academic_schema.academic_terms t ON str.academic_term_id = t.id
         JOIN academic_schema.student_class_enrollments sce ON str.student_enrollment_id = sce.id
         WHERE t.academic_year_id = $1 AND t.is_final_term = TRUE",
    )
    .bind(source_academic_year_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(db_err)?;

    let mut graduated_count = 0usize;
    let mut promoted_count = 0usize;
    let mut retained_count = 0usize;

    for (student_id, decision, next_grade_level_id, _old_class_room_id) in reports {
        if decision == "GRADUATED" {
            let cert_no = format!("IJZ-{}-{}", source_academic_year_id, student_id);
            sqlx::query(
                "UPDATE academic_schema.students
                 SET current_status = 'GRADUATED',
                     graduation_year_id = $2,
                     graduated_at = CURRENT_DATE,
                     certificate_number = COALESCE(certificate_number, $3),
                     updated_at = NOW()
                 WHERE id = $1",
            )
            .bind(student_id)
            .bind(source_academic_year_id)
            .bind(&cert_no)
            .execute(&mut *tx)
            .await
            .map_err(db_err)?;
            graduated_count += 1;
        } else if (decision == "PROMOTED" || decision == "RETAINED")
            && let Some(target_year_id) = req.target_academic_year_id
            && let Some(grade_id) = next_grade_level_id
        {
            let target_room = sqlx::query_scalar::<_, i64>(
                "SELECT cr.id
                 FROM academic_schema.class_rooms cr
                 LEFT JOIN academic_schema.student_class_enrollments sce
                   ON sce.class_room_id = cr.id AND sce.academic_year_id = cr.academic_year_id
                 WHERE cr.academic_year_id = $1 AND cr.grade_level_id = $2
                 GROUP BY cr.id
                 HAVING COUNT(sce.id) < cr.capacity
                 ORDER BY COUNT(sce.id) ASC
                 LIMIT 1",
            )
            .bind(target_year_id)
            .bind(grade_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_err)?;

            if let Some(room_id) = target_room {
                let method = if decision == "PROMOTED" {
                    "PROMOTION"
                } else {
                    "RETENTION"
                };
                sqlx::query(
                    "INSERT INTO academic_schema.student_class_enrollments
                     (student_id, class_room_id, academic_year_id, placement_method)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (student_id, academic_year_id) DO NOTHING",
                )
                .bind(student_id)
                .bind(room_id)
                .bind(target_year_id)
                .bind(method)
                .execute(&mut *tx)
                .await
                .map_err(db_err)?;

                if decision == "PROMOTED" {
                    promoted_count += 1;
                } else {
                    retained_count += 1;
                }
            }
        }
    }

    tx.commit().await.map_err(db_err)?;
    Ok(AcademicYearRolloverResponse {
        graduated_count,
        promoted_count,
        retained_count,
    })
}

// ============================================================================
// 4. GRADING, ATTENDANCE & TERM REPORT CALCULATION
// ============================================================================

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct GradeComponentItem {
    pub id: i64,
    pub academic_term_id: i64,
    pub teaching_assignment_id: i64,
    pub name: String,
    pub weight_percentage: f64,
    pub max_score: f64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateGradeComponentRequest {
    pub academic_term_id: i64,
    pub teaching_assignment_id: i64,
    pub name: String,
    pub weight_percentage: f64,
    pub max_score: f64,
}

pub async fn list_grade_components(
    pool: &Pool<Postgres>,
    academic_term_id: Option<i64>,
    teaching_assignment_id: Option<i64>,
) -> Result<Vec<GradeComponentItem>, String> {
    sqlx::query_as::<_, GradeComponentItem>(
        "SELECT id, academic_term_id, teaching_assignment_id, name,
                weight_percentage::DOUBLE PRECISION AS weight_percentage,
                max_score::DOUBLE PRECISION AS max_score
         FROM academic_schema.grade_components
         WHERE ($1::BIGINT IS NULL OR academic_term_id = $1)
           AND ($2::BIGINT IS NULL OR teaching_assignment_id = $2)
         ORDER BY id",
    )
    .bind(academic_term_id)
    .bind(teaching_assignment_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)
}

pub async fn create_grade_component(
    pool: &Pool<Postgres>,
    req: &CreateGradeComponentRequest,
) -> Result<GradeComponentItem, String> {
    sqlx::query_as::<_, GradeComponentItem>(
        "INSERT INTO academic_schema.grade_components
         (academic_term_id, teaching_assignment_id, name, weight_percentage, max_score)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, academic_term_id, teaching_assignment_id, name,
                   weight_percentage::DOUBLE PRECISION AS weight_percentage,
                   max_score::DOUBLE PRECISION AS max_score",
    )
    .bind(req.academic_term_id)
    .bind(req.teaching_assignment_id)
    .bind(&req.name)
    .bind(req.weight_percentage)
    .bind(req.max_score)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpsertStudentGradeRequest {
    pub grade_component_id: i64,
    pub student_enrollment_id: i64,
    pub score: f64,
    pub teacher_notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct StudentGradeItem {
    pub id: i64,
    pub grade_component_id: i64,
    pub student_enrollment_id: i64,
    pub score: f64,
    pub teacher_notes: Option<String>,
}

pub async fn upsert_student_grade(
    pool: &Pool<Postgres>,
    req: &UpsertStudentGradeRequest,
) -> Result<StudentGradeItem, String> {
    sqlx::query_as::<_, StudentGradeItem>(
        "INSERT INTO academic_schema.student_grades
         (grade_component_id, student_enrollment_id, score, teacher_notes)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (grade_component_id, student_enrollment_id)
         DO UPDATE SET score = EXCLUDED.score,
                       teacher_notes = COALESCE(EXCLUDED.teacher_notes, academic_schema.student_grades.teacher_notes),
                       graded_at = NOW()
         RETURNING id, grade_component_id, student_enrollment_id,
                   score::DOUBLE PRECISION AS score, teacher_notes",
    )
    .bind(req.grade_component_id)
    .bind(req.student_enrollment_id)
    .bind(req.score)
    .bind(&req.teacher_notes)
    .fetch_one(pool)
    .await
    .map_err(db_err)
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CalculateSubjectSummariesRequest {
    pub academic_term_id: i64,
    pub teaching_assignment_id: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CalculateCountResponse {
    pub processed_count: usize,
}

pub async fn calculate_subject_summaries(
    pool: &Pool<Postgres>,
    req: &CalculateSubjectSummariesRequest,
) -> Result<CalculateCountResponse, String> {
    let min_passing = sqlx::query_scalar::<_, f64>(
        "SELECT s.minimum_passing_grade::DOUBLE PRECISION
         FROM academic_schema.teaching_assignments ta
         JOIN academic_schema.subjects s ON ta.subject_id = s.id
         WHERE ta.id = $1",
    )
    .bind(req.teaching_assignment_id)
    .fetch_optional(pool)
    .await
    .map_err(db_err)?
    .ok_or_else(|| "Teaching assignment not found".to_string())?;

    let rows = sqlx::query_as::<_, (i64, f64)>(
        "SELECT sg.student_enrollment_id,
                COALESCE(SUM((sg.score / NULLIF(gc.max_score, 0)) * gc.weight_percentage), 0)::DOUBLE PRECISION AS final_score
         FROM academic_schema.grade_components gc
         JOIN academic_schema.student_grades sg ON sg.grade_component_id = gc.id
         WHERE gc.academic_term_id = $1 AND gc.teaching_assignment_id = $2
         GROUP BY sg.student_enrollment_id",
    )
    .bind(req.academic_term_id)
    .bind(req.teaching_assignment_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)?;

    let mut processed_count = 0usize;
    for (enrollment_id, final_score) in rows {
        let predicate = if final_score >= 90.0 {
            "A"
        } else if final_score >= 80.0 {
            "B"
        } else if final_score >= min_passing {
            "C"
        } else {
            "D"
        };
        let is_passed = final_score >= min_passing;

        sqlx::query(
            "INSERT INTO academic_schema.subject_term_summaries
             (academic_term_id, teaching_assignment_id, student_enrollment_id, final_score, predicate, is_passed)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (academic_term_id, teaching_assignment_id, student_enrollment_id)
             DO UPDATE SET final_score = EXCLUDED.final_score,
                           predicate = EXCLUDED.predicate,
                           is_passed = EXCLUDED.is_passed",
        )
        .bind(req.academic_term_id)
        .bind(req.teaching_assignment_id)
        .bind(enrollment_id)
        .bind(final_score)
        .bind(predicate)
        .bind(is_passed)
        .execute(pool)
        .await
        .map_err(db_err)?;

        processed_count += 1;
    }

    Ok(CalculateCountResponse { processed_count })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateReportAttendanceRequest {
    pub attendance_sick: i16,
    pub attendance_permit: i16,
    pub attendance_absent: i16,
    pub homeroom_notes: Option<String>,
    pub final_decision: Option<String>,
}

pub async fn update_report_attendance(
    pool: &Pool<Postgres>,
    report_id: i64,
    req: &UpdateReportAttendanceRequest,
) -> Result<(), String> {
    let res = sqlx::query(
        "UPDATE academic_schema.student_term_reports
         SET attendance_sick = $2,
             attendance_permit = $3,
             attendance_absent = $4,
             homeroom_notes = COALESCE($5, homeroom_notes),
             final_decision = COALESCE($6, final_decision)
         WHERE id = $1",
    )
    .bind(report_id)
    .bind(req.attendance_sick)
    .bind(req.attendance_permit)
    .bind(req.attendance_absent)
    .bind(&req.homeroom_notes)
    .bind(&req.final_decision)
    .execute(pool)
    .await
    .map_err(db_err)?;

    if res.rows_affected() == 0 {
        return Err("Term report not found".to_string());
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CalculateTermReportsRequest {
    pub academic_term_id: i64,
    pub class_room_id: i64,
}

pub async fn calculate_term_reports(
    pool: &Pool<Postgres>,
    req: &CalculateTermReportsRequest,
) -> Result<CalculateCountResponse, String> {
    let rows = sqlx::query_as::<_, (i64, f64, i16)>(
        "WITH avgs AS (
            SELECT sce.id AS enrollment_id,
                   AVG(sts.final_score)::DOUBLE PRECISION AS avg_score
            FROM academic_schema.student_class_enrollments sce
            JOIN academic_schema.subject_term_summaries sts
              ON sts.student_enrollment_id = sce.id AND sts.academic_term_id = $1
            WHERE sce.class_room_id = $2
            GROUP BY sce.id
         )
         SELECT enrollment_id, avg_score,
                DENSE_RANK() OVER (ORDER BY avg_score DESC)::SMALLINT AS class_rank
         FROM avgs",
    )
    .bind(req.academic_term_id)
    .bind(req.class_room_id)
    .fetch_all(pool)
    .await
    .map_err(db_err)?;

    let mut processed_count = 0usize;
    for (enrollment_id, avg_score, class_rank) in rows {
        sqlx::query(
            "INSERT INTO academic_schema.student_term_reports
             (academic_term_id, student_enrollment_id, average_score, class_rank)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (academic_term_id, student_enrollment_id)
             DO UPDATE SET average_score = EXCLUDED.average_score,
                           class_rank = EXCLUDED.class_rank",
        )
        .bind(req.academic_term_id)
        .bind(enrollment_id)
        .bind(avg_score)
        .bind(class_rank)
        .execute(pool)
        .await
        .map_err(db_err)?;
        processed_count += 1;
    }

    Ok(CalculateCountResponse { processed_count })
}
