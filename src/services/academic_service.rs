use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Pool, Postgres};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::academic::{
    AdmissionRow, AdmissionStatusRow, IdRow, StudentDetailRow, StudentInsertRow, TermReportRow,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterAdmission {
    pub academic_year_id: i64,
    pub admission_period_id: Option<i64>,
    pub target_grade_level_id: Option<i16>,
    pub target_class_room_id: Option<i64>,
    pub full_name: String,
    pub gender: String,
    pub religion: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: String,
    pub previous_school: Option<String>,
    pub nisn: Option<String>,
    pub national_id: Option<String>,
    pub admission_track: String,
    pub is_twin: Option<bool>,
    pub sibling_group_id: Option<String>,
    pub criteria_scores: Option<Value>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdmissionResponse {
    pub id: i64,
    pub registration_number: String,
    pub status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EnrollStudent {
    pub admission_id: i64,
    pub class_room_id: i64,
    pub academic_year_id: i64,
    pub nisn: Option<String>,
    pub address: Option<String>,
    pub guardian_name: Option<String>,
    pub guardian_phone: Option<String>,
    pub placement_method: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EnrollmentResponse {
    pub student_id: i64,
    pub nis: String,
    pub enrollment_id: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StudentDetailResponse {
    pub id: i64,
    pub nis: String,
    pub nisn: Option<String>,
    pub full_name: String,
    pub gender: String,
    pub birth_place: Option<String>,
    pub birth_date: String,
    pub religion: Option<String>,
    pub address: Option<String>,
    pub guardian_name: Option<String>,
    pub guardian_phone: Option<String>,
    pub current_status: String,
    pub graduated_at: Option<String>,
    pub certificate_number: Option<String>,
    pub registration_number: Option<String>,
    pub entry_year_name: Option<String>,
    pub graduation_year_name: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TermReportResponse {
    pub id: i64,
    pub average_score: Option<f64>,
    pub class_rank: Option<i16>,
    pub attendance_sick: i16,
    pub attendance_permit: i16,
    pub attendance_absent: i16,
    pub homeroom_notes: Option<String>,
    pub final_decision: String,
    pub is_published: bool,
    pub term_name: String,
    pub academic_year_name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAdmissionPeriodRequest {
    pub academic_year_id: i64,
    pub name: String,
    pub grade_level_id: Option<i16>,
    pub admission_type: Option<String>,
    pub registration_start_at: String,
    pub registration_end_at: String,
    pub verification_end_at: Option<String>,
    pub announcement_at: Option<String>,
    pub enrollment_deadline_at: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionPeriodResponse {
    pub id: i64,
    pub academic_year_id: i64,
    pub name: String,
    pub admission_type: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpsertAdmissionQuotaRequest {
    pub admission_period_id: i64,
    pub track: String,
    pub grade_level_id: Option<i16>,
    pub quota_total: i32,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionQuotaResponse {
    pub id: i64,
    pub admission_period_id: i64,
    pub track: String,
    pub grade_level_id: Option<i16>,
    pub quota_total: i32,
    pub quota_used: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdmissionDecisionRequest {
    pub status: String,
    pub reason: Option<String>,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdmissionDocumentRequest {
    #[serde(default)]
    pub admission_id: i64,
    pub document_type: String,
    pub file_url: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdmissionDocumentResponse {
    pub id: i64,
    pub admission_id: i64,
    pub document_type: String,
    pub file_url: String,
    pub verification_status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTransferRequest {
    pub admission_id: Option<i64>,
    pub student_id: Option<i64>,
    pub origin_school_name: String,
    pub origin_nisn: Option<String>,
    pub transfer_date: Option<String>,
    pub target_academic_year_id: i64,
    pub target_academic_term_id: Option<i64>,
    pub target_grade_level_id: Option<i16>,
    pub target_class_room_id: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TransferResponse {
    pub id: i64,
    pub origin_school_name: String,
    pub target_academic_year_id: i64,
    pub status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TransferGradeConversionRequest {
    #[serde(default)]
    pub transfer_id: i64,
    pub subject_id: i64,
    pub source_score: Option<f64>,
    pub converted_score: f64,
    pub source_term_name: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTeacherVacancyRequest {
    pub academic_year_id: i64,
    pub subject_id: Option<i64>,
    pub grade_level_id: Option<i16>,
    pub position_title: String,
    pub employment_type: Option<String>,
    pub quota: Option<i32>,
    pub required_documents: Option<Value>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TeacherVacancyResponse {
    pub id: i64,
    pub academic_year_id: i64,
    pub position_title: String,
    pub employment_type: String,
    pub quota: i32,
    pub status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTeacherApplicationRequest {
    pub vacancy_id: i64,
    pub applicant_user_id: Option<i64>,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub education_level: Option<String>,
    pub major: Option<String>,
    pub years_experience: Option<i16>,
    pub documents: Option<Value>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct TeacherApplicationResponse {
    pub id: i64,
    pub vacancy_id: i64,
    pub full_name: String,
    pub status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TeacherApplicationDecisionRequest {
    pub status: String,
    pub reason: Option<String>,
    pub actor_user_id: Option<i64>,
}

pub async fn create_admission(
    pool: &Pool<Postgres>,
    req: &RegisterAdmission,
    applicant_user_id: Option<i64>,
) -> Result<AdmissionResponse, AppError> {
    if req.full_name.trim().is_empty() {
        return Err(AppError::bad_request("full_name is required"));
    }
    let gender = req.gender.trim().to_uppercase();
    if !matches!(gender.as_str(), "L" | "P") {
        return Err(AppError::bad_request("gender must be 'L' or 'P'"));
    }
    let track = req.admission_track.trim().to_uppercase();
    if !matches!(
        track.as_str(),
        "ZONASI" | "PRESTASI" | "AFIRMASI" | "PERPINDAHAN" | "REGULER"
    ) {
        return Err(AppError::bad_request(
            "admission_track must be one of ZONASI, PRESTASI, AFIRMASI, PERPINDAHAN, REGULER",
        ));
    }

    if applicant_user_id.is_none()
        && let Some(period_id) = req.admission_period_id
    {
        let is_active: Option<bool> = sqlx::query_scalar(
            "SELECT is_active FROM academic_schema.admission_periods WHERE id = $1",
        )
        .bind(period_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

        match is_active {
            None => return Err(AppError::not_found("Admission period not found")),
            Some(false) => {
                return Err(AppError::bad_request(
                    "Admission period is not currently active",
                ));
            }
            Some(true) => {}
        }
    }

    let reg_no = format!(
        "PPDB-{}",
        Uuid::new_v4().simple().to_string()[..8].to_uppercase()
    );
    let row = sqlx::query_as::<_, AdmissionRow>(
        r#"
        INSERT INTO academic_schema.admissions (
            applicant_user_id, registration_number, academic_year_id, admission_period_id,
            target_grade_level_id, target_class_room_id, full_name, gender, religion,
            birth_place, birth_date, previous_school, nisn, national_id,
            admission_track, is_twin, sibling_group_id, criteria_scores, notes
        )
        VALUES (
            $1, $2, $3, $4,
            $5, $6, $7, $8, $9,
            $10, $11::date, $12, $13, $14,
            $15, COALESCE($16, FALSE), $17, COALESCE($18, '{}'::jsonb), $19
        )
        RETURNING id, registration_number, status
        "#,
    )
    .bind(applicant_user_id)
    .bind(&reg_no)
    .bind(req.academic_year_id)
    .bind(req.admission_period_id)
    .bind(req.target_grade_level_id)
    .bind(req.target_class_room_id)
    .bind(req.full_name.trim())
    .bind(&gender)
    .bind(req.religion.as_deref())
    .bind(req.birth_place.as_deref())
    .bind(req.birth_date.trim())
    .bind(req.previous_school.as_deref())
    .bind(req.nisn.as_deref())
    .bind(req.national_id.as_deref())
    .bind(&track)
    .bind(req.is_twin)
    .bind(req.sibling_group_id.as_deref())
    .bind(&req.criteria_scores)
    .bind(req.notes.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::bad_request(e.to_string()))?;

    Ok(AdmissionResponse {
        id: row.id,
        registration_number: row.registration_number,
        status: row.status,
    })
}

pub async fn enroll_student(
    pool: &Pool<Postgres>,
    req: &EnrollStudent,
) -> Result<EnrollmentResponse, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    let admission = sqlx::query_as::<_, AdmissionStatusRow>(
        "SELECT id, status FROM academic_schema.admissions WHERE id = $1",
    )
    .bind(req.admission_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Admission not found"))?;

    if admission.status != "ACCEPTED" {
        return Err(AppError::bad_request(
            "Admission must be ACCEPTED before enrollment",
        ));
    }

    let nis = format!(
        "NIS-{}",
        Uuid::new_v4().simple().to_string()[..8].to_uppercase()
    );

    let student = sqlx::query_as::<_, StudentInsertRow>(
        r#"
        INSERT INTO academic_schema.students (
            user_id, admission_id, nis, nisn, full_name, gender, birth_place,
            birth_date, religion, address, guardian_name, guardian_phone,
            is_twin, sibling_group_id, entry_year_id
        )
        SELECT
            a.applicant_user_id, a.id, $2, COALESCE($3, a.nisn), a.full_name, a.gender, a.birth_place,
            a.birth_date, a.religion, $4, $5, $6,
            a.is_twin, a.sibling_group_id, $7
        FROM academic_schema.admissions a
        WHERE a.id = $1
        RETURNING id, nis
        "#,
    )
    .bind(req.admission_id)
    .bind(&nis)
    .bind(req.nisn.as_deref())
    .bind(req.address.as_deref())
    .bind(req.guardian_name.as_deref())
    .bind(req.guardian_phone.as_deref())
    .bind(req.academic_year_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::bad_request(e.to_string()))?;

    let placement_method = req
        .placement_method
        .as_deref()
        .unwrap_or("MANUAL")
        .to_uppercase();

    let enrollment = sqlx::query_as::<_, IdRow>(
        r#"
        INSERT INTO academic_schema.student_class_enrollments (
            student_id, class_room_id, academic_year_id, placement_method
        )
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(student.id)
    .bind(req.class_room_id)
    .bind(req.academic_year_id)
    .bind(&placement_method)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::bad_request(e.to_string()))?;

    sqlx::query(
        r#"
        UPDATE academic_schema.admissions
        SET status = 'ENROLLED', enrolled_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(req.admission_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::database(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::database(e.to_string()))?;

    Ok(EnrollmentResponse {
        student_id: student.id,
        nis: student.nis,
        enrollment_id: enrollment.id,
    })
}

pub async fn get_student(
    pool: &Pool<Postgres>,
    student_id: i64,
) -> Result<StudentDetailResponse, AppError> {
    let row = sqlx::query_as::<_, StudentDetailRow>(
        r#"
        SELECT
            s.id, s.nis, s.nisn, s.full_name, s.gender::text AS gender, s.birth_place,
            s.birth_date::text AS birth_date, s.religion, s.address,
            s.guardian_name, s.guardian_phone, s.current_status,
            s.graduated_at::text AS graduated_at, s.certificate_number,
            a.registration_number,
            ey.name AS entry_year_name,
            gy.name AS graduation_year_name
        FROM academic_schema.students s
        LEFT JOIN academic_schema.admissions a ON a.id = s.admission_id
        LEFT JOIN academic_schema.academic_years ey ON ey.id = s.entry_year_id
        LEFT JOIN academic_schema.academic_years gy ON gy.id = s.graduation_year_id
        WHERE s.id = $1
        "#,
    )
    .bind(student_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Student not found"))?;

    Ok(StudentDetailResponse {
        id: row.id,
        nis: row.nis,
        nisn: row.nisn,
        full_name: row.full_name,
        gender: row.gender,
        birth_place: row.birth_place,
        birth_date: row.birth_date,
        religion: row.religion,
        address: row.address,
        guardian_name: row.guardian_name,
        guardian_phone: row.guardian_phone,
        current_status: row.current_status,
        graduated_at: row.graduated_at,
        certificate_number: row.certificate_number,
        registration_number: row.registration_number,
        entry_year_name: row.entry_year_name,
        graduation_year_name: row.graduation_year_name,
    })
}

pub async fn publish_term_report(
    pool: &Pool<Postgres>,
    report_id: i64,
    published: bool,
    decided_by_teacher_id: i64,
) -> Result<(), String> {
    let res = sqlx::query(
        r#"
        UPDATE academic_schema.student_term_reports
        SET is_published = $2, decided_by_teacher_id = $3, decided_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(report_id)
    .bind(published)
    .bind(decided_by_teacher_id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    if res.rows_affected() == 0 {
        return Err("Term report not found".to_string());
    }
    Ok(())
}

pub async fn get_term_report(
    pool: &Pool<Postgres>,
    student_id: i64,
    academic_term_id: i64,
) -> Result<TermReportResponse, AppError> {
    let row = sqlx::query_as::<_, TermReportRow>(
        r#"
        SELECT
            r.id,
            r.average_score::double precision AS average_score,
            r.class_rank,
            r.attendance_sick,
            r.attendance_permit,
            r.attendance_absent,
            r.homeroom_notes,
            r.final_decision,
            r.is_published,
            t.name AS term_name,
            y.name AS academic_year_name
        FROM academic_schema.student_term_reports r
        JOIN academic_schema.student_class_enrollments e ON e.id = r.student_enrollment_id
        JOIN academic_schema.academic_terms t ON t.id = r.academic_term_id
        JOIN academic_schema.academic_years y ON y.id = t.academic_year_id
        WHERE e.student_id = $1 AND r.academic_term_id = $2
        "#,
    )
    .bind(student_id)
    .bind(academic_term_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Term report not found"))?;

    Ok(TermReportResponse {
        id: row.id,
        average_score: row.average_score,
        class_rank: row.class_rank,
        attendance_sick: row.attendance_sick,
        attendance_permit: row.attendance_permit,
        attendance_absent: row.attendance_absent,
        homeroom_notes: row.homeroom_notes,
        final_decision: row.final_decision,
        is_published: row.is_published,
        term_name: row.term_name,
        academic_year_name: row.academic_year_name,
    })
}

pub async fn create_admission_period(
    pool: &Pool<Postgres>,
    req: &CreateAdmissionPeriodRequest,
) -> Result<AdmissionPeriodResponse, String> {
    sqlx::query_as::<_, AdmissionPeriodResponse>(
        r#"
        INSERT INTO academic_schema.admission_periods (
            academic_year_id, name, grade_level_id, admission_type,
            registration_start_at, registration_end_at, verification_end_at,
            announcement_at, enrollment_deadline_at
        )
        VALUES (
            $1, $2, $3, COALESCE($4, 'PPDB'),
            $5::timestamptz, $6::timestamptz, $7::timestamptz,
            $8::timestamptz, $9::timestamptz
        )
        RETURNING id, academic_year_id, name, admission_type, is_active
        "#,
    )
    .bind(req.academic_year_id)
    .bind(req.name.trim())
    .bind(req.grade_level_id)
    .bind(req.admission_type.as_deref())
    .bind(req.registration_start_at.trim())
    .bind(req.registration_end_at.trim())
    .bind(req.verification_end_at.as_deref())
    .bind(req.announcement_at.as_deref())
    .bind(req.enrollment_deadline_at.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn upsert_admission_quota(
    pool: &Pool<Postgres>,
    req: &UpsertAdmissionQuotaRequest,
) -> Result<AdmissionQuotaResponse, String> {
    sqlx::query_as::<_, AdmissionQuotaResponse>(
        r#"
        INSERT INTO academic_schema.admission_quotas (
            admission_period_id, track, grade_level_id, quota_total
        )
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (admission_period_id, track, grade_level_id)
        DO UPDATE SET quota_total = EXCLUDED.quota_total, updated_at = NOW()
        RETURNING id, admission_period_id, track, grade_level_id, quota_total, quota_used
        "#,
    )
    .bind(req.admission_period_id)
    .bind(req.track.trim().to_uppercase())
    .bind(req.grade_level_id)
    .bind(req.quota_total)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn decide_admission(
    pool: &Pool<Postgres>,
    id: i64,
    req: &AdmissionDecisionRequest,
) -> Result<AdmissionResponse, String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let current = sqlx::query_as::<_, AdmissionStatusRow>(
        "SELECT id, status FROM academic_schema.admissions WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Admission not found".to_string())?;

    let new_status = req.status.trim().to_uppercase();
    let updated = sqlx::query_as::<_, AdmissionRow>(
        r#"
        UPDATE academic_schema.admissions
        SET status = $2, decision_reason = COALESCE($3, decision_reason),
            verified_by = COALESCE($4, verified_by),
            verified_at = CASE WHEN $2 = 'VERIFIED' THEN NOW() ELSE verified_at END
        WHERE id = $1
        RETURNING id, registration_number, status
        "#,
    )
    .bind(id)
    .bind(&new_status)
    .bind(req.reason.as_deref())
    .bind(req.actor_user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query(
        r#"
        INSERT INTO academic_schema.admission_status_history (
            admission_id, from_status, to_status, reason, actor_user_id
        )
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(id)
    .bind(&current.status)
    .bind(&new_status)
    .bind(req.reason.as_deref())
    .bind(req.actor_user_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    tx.commit().await.map_err(|e| e.to_string())?;

    Ok(AdmissionResponse {
        id: updated.id,
        registration_number: updated.registration_number,
        status: updated.status,
    })
}

pub async fn add_admission_document(
    pool: &Pool<Postgres>,
    req: &AdmissionDocumentRequest,
) -> Result<AdmissionDocumentResponse, String> {
    sqlx::query_as::<_, AdmissionDocumentResponse>(
        r#"
        INSERT INTO academic_schema.admission_documents (
            admission_id, document_type, file_url, notes
        )
        VALUES ($1, $2, $3, $4)
        RETURNING id, admission_id, document_type, file_url, verification_status
        "#,
    )
    .bind(req.admission_id)
    .bind(req.document_type.trim())
    .bind(req.file_url.trim())
    .bind(req.notes.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

/// Public-safe document attachment that checks admission existence and open status.
pub async fn add_public_admission_document(
    pool: &Pool<Postgres>,
    req: &AdmissionDocumentRequest,
) -> Result<AdmissionDocumentResponse, AppError> {
    if req.document_type.trim().is_empty() || req.file_url.trim().is_empty() {
        return Err(AppError::bad_request(
            "document_type and file_url are required",
        ));
    }

    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM academic_schema.admissions WHERE id = $1")
            .bind(req.admission_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

    match status.as_deref() {
        None => return Err(AppError::not_found("Admission registration not found")),
        Some("REJECTED") | Some("ENROLLED") => {
            return Err(AppError::bad_request(
                "Documents cannot be uploaded for closed admissions",
            ));
        }
        Some(_) => {}
    }

    add_admission_document(pool, req)
        .await
        .map_err(AppError::bad_request)
}

pub async fn create_transfer(
    pool: &Pool<Postgres>,
    req: &CreateTransferRequest,
) -> Result<TransferResponse, String> {
    sqlx::query_as::<_, TransferResponse>(
        r#"
        INSERT INTO academic_schema.student_transfers (
            admission_id, student_id, origin_school_name, origin_nisn, transfer_date,
            target_academic_year_id, target_academic_term_id, target_grade_level_id,
            target_class_room_id, notes
        )
        VALUES ($1, $2, $3, $4, $5::date, $6, $7, $8, $9, $10)
        RETURNING id, origin_school_name, target_academic_year_id, status
        "#,
    )
    .bind(req.admission_id)
    .bind(req.student_id)
    .bind(req.origin_school_name.trim())
    .bind(req.origin_nisn.as_deref())
    .bind(req.transfer_date.as_deref())
    .bind(req.target_academic_year_id)
    .bind(req.target_academic_term_id)
    .bind(req.target_grade_level_id)
    .bind(req.target_class_room_id)
    .bind(req.notes.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn add_transfer_grade_conversion(
    pool: &Pool<Postgres>,
    req: &TransferGradeConversionRequest,
) -> Result<i64, String> {
    let row = sqlx::query_as::<_, IdRow>(
        r#"
        INSERT INTO academic_schema.transfer_grade_conversions (
            transfer_id, subject_id, source_score, converted_score, source_term_name, notes
        )
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id
        "#,
    )
    .bind(req.transfer_id)
    .bind(req.subject_id)
    .bind(req.source_score)
    .bind(req.converted_score)
    .bind(req.source_term_name.as_deref())
    .bind(req.notes.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(row.id)
}

pub async fn create_teacher_vacancy(
    pool: &Pool<Postgres>,
    req: &CreateTeacherVacancyRequest,
) -> Result<TeacherVacancyResponse, String> {
    sqlx::query_as::<_, TeacherVacancyResponse>(
        r#"
        INSERT INTO academic_schema.teacher_vacancies (
            academic_year_id, subject_id, grade_level_id, position_title,
            employment_type, quota, required_documents, opened_at
        )
        VALUES (
            $1, $2, $3, $4,
            COALESCE($5, 'CONTRACT'), COALESCE($6, 1), COALESCE($7, '[]'::jsonb), NOW()
        )
        RETURNING id, academic_year_id, position_title, employment_type, quota, status
        "#,
    )
    .bind(req.academic_year_id)
    .bind(req.subject_id)
    .bind(req.grade_level_id)
    .bind(req.position_title.trim())
    .bind(req.employment_type.as_deref())
    .bind(req.quota)
    .bind(&req.required_documents)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn create_teacher_application(
    pool: &Pool<Postgres>,
    req: &CreateTeacherApplicationRequest,
) -> Result<TeacherApplicationResponse, String> {
    sqlx::query_as::<_, TeacherApplicationResponse>(
        r#"
        INSERT INTO academic_schema.teacher_applications (
            vacancy_id, applicant_user_id, full_name, email, phone, nip, nuptk,
            education_level, major, years_experience, documents, notes
        )
        VALUES (
            $1, $2, $3, $4, $5, $6, $7,
            $8, $9, COALESCE($10, 0), COALESCE($11, '[]'::jsonb), $12
        )
        RETURNING id, vacancy_id, full_name, status
        "#,
    )
    .bind(req.vacancy_id)
    .bind(req.applicant_user_id)
    .bind(req.full_name.trim())
    .bind(req.email.as_deref())
    .bind(req.phone.as_deref())
    .bind(req.nip.as_deref())
    .bind(req.nuptk.as_deref())
    .bind(req.education_level.as_deref())
    .bind(req.major.as_deref())
    .bind(req.years_experience)
    .bind(&req.documents)
    .bind(req.notes.as_deref())
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())
}

pub async fn decide_teacher_application(
    pool: &Pool<Postgres>,
    id: i64,
    req: &TeacherApplicationDecisionRequest,
) -> Result<TeacherApplicationResponse, String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let current = sqlx::query_as::<_, AdmissionStatusRow>(
        "SELECT id, status FROM academic_schema.teacher_applications WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Teacher application not found".to_string())?;

    let new_status = req.status.trim().to_uppercase();
    let updated = sqlx::query_as::<_, TeacherApplicationResponse>(
        r#"
        UPDATE academic_schema.teacher_applications
        SET status = $2, notes = COALESCE($3, notes),
            decided_by = COALESCE($4, decided_by), decided_at = NOW()
        WHERE id = $1
        RETURNING id, vacancy_id, full_name, status
        "#,
    )
    .bind(id)
    .bind(&new_status)
    .bind(req.reason.as_deref())
    .bind(req.actor_user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query(
        r#"
        INSERT INTO academic_schema.teacher_application_status_history (
            teacher_application_id, from_status, to_status, reason, actor_user_id
        )
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(id)
    .bind(&current.status)
    .bind(&new_status)
    .bind(req.reason.as_deref())
    .bind(req.actor_user_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(updated)
}
