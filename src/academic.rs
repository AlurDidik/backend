/// Academic Service for academic_schema
/// Handles PPDB, students, teachers, grades, reports, and academic operations
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use utoipa::ToSchema;
use uuid::Uuid;

/// Request body for student registration (PPDB)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterAdmission {
    pub academic_year_id: i64,
    pub admission_period_id: Option<i64>,
    pub target_grade_level_id: Option<i32>,
    pub full_name: String,
    pub gender: String, // 'L' or 'P'
    pub birth_place: String,
    pub birth_date: String, // YYYY-MM-DD
    pub religion: String,
    pub previous_school: String,
    pub admission_track: String, // ZONASI, PRESTASI, AFIRMASI, PERPINDAHAN, REGULER
    pub is_twin: bool,
    pub sibling_group_id: Option<String>,
    pub nisn: Option<String>,
    pub national_id: Option<String>,
    pub criteria_scores: serde_json::Value,
}

/// Response for admission creation
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdmissionResponse {
    pub admission_id: i64,
    pub registration_number: String,
    pub status: String,
}

/// Create new admission (PPDB/mutasi masuk).
/// Enforces: active period window, duplicate identity in same academic year, and quota availability.
pub async fn create_admission(
    pool: &Pool<Postgres>,
    data: &RegisterAdmission,
    applicant_user_id: i64,
) -> Result<AdmissionResponse, String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;

    // Duplicate guard (same year + name + birth date, active statuses).
    let duplicate = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM academic_schema.admissions
         WHERE academic_year_id = $1 AND LOWER(full_name) = LOWER($2) AND birth_date = $3::date
           AND status NOT IN ('REJECTED','CANCELLED','EXPIRED')
         LIMIT 1",
    )
    .bind(data.academic_year_id)
    .bind(&data.full_name)
    .bind(&data.birth_date)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
    if duplicate.is_some() {
        return Err(crate::tr!("academic.admission_duplicate"));
    }

    // Period window check (when period is specified).
    if let Some(period_id) = data.admission_period_id {
        let period_ok = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(
                SELECT 1 FROM academic_schema.admission_periods
                WHERE id=$1 AND academic_year_id=$2 AND is_active=TRUE
                  AND NOW() BETWEEN registration_start_at AND registration_end_at
            )",
        )
        .bind(period_id)
        .bind(data.academic_year_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
        if !period_ok {
            return Err(crate::tr!("academic.admission_period_closed"));
        }

        // Quota check/reserve for the track (if quota row exists).
        let quota = sqlx::query_as::<_, (i64,i32,i32)>(
            "SELECT id, quota_total, quota_used FROM academic_schema.admission_quotas
             WHERE admission_period_id=$1 AND track=$2 AND (grade_level_id IS NOT DISTINCT FROM $3) AND is_active=TRUE
             FOR UPDATE")
            .bind(period_id).bind(&data.admission_track).bind(data.target_grade_level_id)
            .fetch_optional(&mut *tx).await
            .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
        if let Some((quota_id, total, used)) = quota {
            if used >= total {
                return Err(crate::tr!("academic.admission_quota_exceeded"));
            }
            sqlx::query("UPDATE academic_schema.admission_quotas SET quota_used = quota_used + 1, updated_at=NOW() WHERE id=$1")
                .bind(quota_id).execute(&mut *tx).await
                .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
        }
    }

    let short_uuid = Uuid::new_v4().simple().to_string();
    let registration_number = format!("REG-{}", &short_uuid[..8].to_uppercase());

    let result = sqlx::query_as::<_, AdmissionRow>(
        "INSERT INTO academic_schema.admissions (
            applicant_user_id, registration_number, academic_year_id, admission_period_id, target_grade_level_id,
            full_name, gender, religion, birth_place, birth_date, previous_school, admission_track,
            is_twin, sibling_group_id, nisn, national_id, criteria_scores, status, created_by, updated_by
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10::DATE,$11,$12,$13,$14,$15,$16,$17,'PENDING',$1,$1)
        RETURNING id, registration_number, status",
    )
    .bind(applicant_user_id)
    .bind(&registration_number)
    .bind(data.academic_year_id)
    .bind(data.admission_period_id)
    .bind(data.target_grade_level_id)
    .bind(&data.full_name)
    .bind(&data.gender)
    .bind(&data.religion)
    .bind(&data.birth_place)
    .bind(&data.birth_date)
    .bind(&data.previous_school)
    .bind(&data.admission_track)
    .bind(data.is_twin)
    .bind(&data.sibling_group_id)
    .bind(&data.nisn)
    .bind(&data.national_id)
    .bind(&data.criteria_scores)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.failed_create_admission", error = e.to_string()))?;

    sqlx::query("INSERT INTO academic_schema.admission_status_history (admission_id, from_status, to_status, reason, actor_user_id) VALUES ($1,NULL,'PENDING','Submitted',$2)")
        .bind(result.id).bind(applicant_user_id).execute(&mut *tx).await
        .map_err(|e| crate::tr!("academic.failed_create_admission", error = e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;

    Ok(AdmissionResponse {
        admission_id: result.id,
        registration_number: result.registration_number,
        status: result.status,
    })
}

/// Request body for student enrollment
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EnrollStudent {
    pub admission_id: i64,
    pub class_room_id: i64,
    pub academic_year_id: i64,
    pub actor_user_id: Option<i64>,
}

/// Response for student enrollment
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EnrollmentResponse {
    pub enrollment_id: i64,
    pub nis: String,
    pub student_id: i64,
}

/// Enroll student using admission data.
/// Validates admission status/deadline, class capacity, creates student+enrollment,
/// marks admission ENROLLED, and assigns STUDENT role to applicant user when present.
pub async fn enroll_student(
    pool: &Pool<Postgres>,
    data: &EnrollStudent,
) -> Result<EnrollmentResponse, String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;

    let admission = sqlx::query_as::<_, AdmissionStatusRow>(
        "SELECT id, status FROM academic_schema.admissions WHERE id = $1 FOR UPDATE",
    )
    .bind(data.admission_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("academic.admission_not_found"))?;

    if admission.status != "ACCEPTED" && admission.status != "ENROLLED" {
        return Err(crate::tr!("academic.admission_must_be_accepted"));
    }

    // Deadline enforcement (auto-expire overdue accepted admissions).
    let overdue = sqlx::query_scalar::<_, bool>(
        "SELECT (enrollment_deadline_at IS NOT NULL AND enrollment_deadline_at < NOW() AND status='ACCEPTED')
         FROM academic_schema.admissions WHERE id=$1")
        .bind(data.admission_id).fetch_one(&mut *tx).await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
    if overdue {
        sqlx::query("UPDATE academic_schema.admissions SET status='EXPIRED', updated_at=NOW(), updated_by=$2 WHERE id=$1")
            .bind(data.admission_id).bind(data.actor_user_id).execute(&mut *tx).await
            .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
        sqlx::query("INSERT INTO academic_schema.admission_status_history (admission_id, from_status, to_status, reason, actor_user_id) VALUES ($1,'ACCEPTED','EXPIRED','Enrollment deadline passed',$2)")
            .bind(data.admission_id).bind(data.actor_user_id).execute(&mut *tx).await
            .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
        tx.commit()
            .await
            .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
        return Err(crate::tr!("academic.admission_enrollment_deadline_passed"));
    }

    // Capacity check (real-time).
    let capacity_ok = sqlx::query_scalar::<_, bool>(
        "SELECT (COUNT(e.id) < cr.capacity)
         FROM academic_schema.class_rooms cr
         LEFT JOIN academic_schema.student_class_enrollments e ON e.class_room_id = cr.id AND e.academic_year_id = $2
         WHERE cr.id = $1
         GROUP BY cr.capacity")
        .bind(data.class_room_id).bind(data.academic_year_id)
        .fetch_optional(&mut *tx).await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?
        .unwrap_or(false);
    if !capacity_ok {
        return Err(crate::tr!("academic.class_capacity_full"));
    }

    // Create student record linked to admission (idempotent by admission_id).
    let nis = format!("NIS-{}-{:06}", data.academic_year_id, data.admission_id);
    let student = sqlx::query_as::<_, StudentInsertRow>(
        "INSERT INTO academic_schema.students (
            user_id, guardian_user_id, admission_id, nis, nisn,
            full_name, gender, birth_place, birth_date, religion,
            current_status, entry_year_id, graduation_year_id, created_by, updated_by
        ) SELECT
            applicant_user_id, NULL, $1, $2, a.nisn,
            full_name, gender, birth_place, birth_date, religion,
            'ACTIVE', academic_year_id, NULL, $3, $3
        FROM academic_schema.admissions a WHERE a.id = $1
        ON CONFLICT (admission_id) DO UPDATE SET updated_by = EXCLUDED.updated_by, updated_at = NOW()
        RETURNING id, nis",
    )
    .bind(data.admission_id)
    .bind(&nis)
    .bind(data.actor_user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.failed_enroll_student", error = e.to_string()))?;

    // Create class enrollment (idempotent per student+year).
    let class_enrollment = sqlx::query_as::<_, IdRow>(
        "INSERT INTO academic_schema.student_class_enrollments (
            student_id, class_room_id, academic_year_id, placement_method, created_by, updated_by
        ) VALUES ($1, $2, $3, 'AUTO_CRITERIA', $4, $4)
        ON CONFLICT (student_id, academic_year_id)
        DO UPDATE SET class_room_id = EXCLUDED.class_room_id, updated_by = EXCLUDED.updated_by, updated_at = NOW()
        RETURNING id",
    )
    .bind(student.id)
    .bind(data.class_room_id)
    .bind(data.academic_year_id)
    .bind(data.actor_user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.failed_create_class_enrollment", error = e.to_string()))?;

    // Mark admission as ENROLLED.
    sqlx::query("UPDATE academic_schema.admissions SET status='ENROLLED', enrolled_at=NOW(), updated_by=$2, updated_at=NOW() WHERE id=$1")
        .bind(data.admission_id).bind(data.actor_user_id).execute(&mut *tx).await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
    sqlx::query("INSERT INTO academic_schema.admission_status_history (admission_id, from_status, to_status, reason, actor_user_id) VALUES ($1,$2,'ENROLLED','Enrolled to class',$3)")
        .bind(data.admission_id).bind(admission.status).bind(data.actor_user_id).execute(&mut *tx).await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;

    // Sync auth role for applicant user (best-effort within same DB).
    sqlx::query(
        "INSERT INTO auth_schema.user_roles (user_id, role_id, assigned_by)
         SELECT a.applicant_user_id, r.id, $2
         FROM academic_schema.admissions a
         JOIN auth_schema.roles r ON r.code = 'STUDENT'
         WHERE a.id = $1 AND a.applicant_user_id IS NOT NULL
         ON CONFLICT (user_id, role_id) DO NOTHING",
    )
    .bind(data.admission_id)
    .bind(data.actor_user_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;

    Ok(EnrollmentResponse {
        enrollment_id: class_enrollment.id,
        nis: student.nis,
        student_id: student.id,
    })
}

/// Get student by ID with full details
pub async fn get_student(
    pool: &Pool<Postgres>,
    student_id: i64,
) -> Result<StudentDetailResponse, String> {
    let student = sqlx::query_as::<_, StudentDetailRow>(
        "SELECT
            s.id, s.nis, s.nisn, s.full_name, s.gender, s.birth_place,
            s.birth_date::TEXT AS birth_date,
            s.religion, s.address, s.guardian_name, s.guardian_phone,
            s.current_status,
            s.graduated_at::TEXT AS graduated_at,
            s.certificate_number,
            a.registration_number,
            y.name AS entry_year_name,
            gy.name AS graduation_year_name
        FROM academic_schema.students s
        LEFT JOIN academic_schema.admissions a ON s.admission_id = a.id
        LEFT JOIN academic_schema.academic_years y ON s.entry_year_id = y.id
        LEFT JOIN academic_schema.academic_years gy ON s.graduation_year_id = gy.id
        WHERE s.id = $1",
    )
    .bind(student_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("academic.student_not_found"))?;

    Ok(StudentDetailResponse {
        id: student.id,
        nis: student.nis,
        nisn: student.nisn,
        full_name: student.full_name,
        gender: student.gender,
        birth_place: student.birth_place,
        birth_date: student.birth_date,
        religion: student.religion,
        address: student.address,
        guardian_name: student.guardian_name,
        guardian_phone: student.guardian_phone,
        current_status: student.current_status,
        graduated_at: student.graduated_at,
        certificate_number: student.certificate_number,
        registration_number: student.registration_number,
        entry_year: student.entry_year_name,
        graduation_year: student.graduation_year_name,
    })
}

/// Student detail response
#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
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
    pub entry_year: Option<String>,
    pub graduation_year: Option<String>,
}

/// Publish student term report
pub async fn publish_term_report(
    pool: &Pool<Postgres>,
    report_id: i64,
    published: bool,
    decided_by_teacher_id: i64,
) -> Result<(), String> {
    sqlx::query(
        "UPDATE academic_schema.student_term_reports
         SET is_published = $1, decided_by_teacher_id = $2, decided_at = NOW()
         WHERE id = $3",
    )
    .bind(published)
    .bind(decided_by_teacher_id)
    .bind(report_id)
    .execute(pool)
    .await
    .map_err(|e| crate::tr!("academic.failed_publish_report", error = e.to_string()))?;

    Ok(())
}

/// Get term report for student
pub async fn get_term_report(
    pool: &Pool<Postgres>,
    student_id: i64,
    academic_term_id: i64,
) -> Result<TermReportResponse, String> {
    let report = sqlx::query_as::<_, TermReportRow>(
        "SELECT
            str.id,
            str.average_score::DOUBLE PRECISION AS average_score,
            str.class_rank,
            str.attendance_sick,
            str.attendance_permit,
            str.attendance_absent,
            str.homeroom_notes,
            str.final_decision,
            str.is_published,
            t.name AS term_name,
            ay.name AS academic_year_name
        FROM academic_schema.student_term_reports str
        JOIN academic_schema.student_class_enrollments sce ON str.student_enrollment_id = sce.id
        JOIN academic_schema.academic_terms t ON str.academic_term_id = t.id
        JOIN academic_schema.academic_years ay ON t.academic_year_id = ay.id
        WHERE sce.student_id = $1 AND str.academic_term_id = $2",
    )
    .bind(student_id)
    .bind(academic_term_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("academic.term_report_not_found"))?;

    Ok(TermReportResponse {
        id: report.id,
        average_score: report.average_score,
        class_rank: report.class_rank.map(i32::from),
        attendance_sick: i32::from(report.attendance_sick),
        attendance_permit: i32::from(report.attendance_permit),
        attendance_absent: i32::from(report.attendance_absent),
        homeroom_notes: report.homeroom_notes,
        final_decision: report.final_decision,
        is_published: report.is_published,
        term_name: report.term_name,
        academic_year: report.academic_year_name,
    })
}

// -----------------------------------------------------------------------------
// PPDB admission periods / quotas / status / documents
// -----------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateAdmissionPeriodRequest {
    pub academic_year_id: i64,
    pub name: String,
    pub grade_level_id: Option<i32>,
    pub admission_type: String,        // PPDB | TRANSFER
    pub registration_start_at: String, // RFC3339
    pub registration_end_at: String,
    pub verification_end_at: Option<String>,
    pub announcement_at: Option<String>,
    pub enrollment_deadline_at: Option<String>,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdmissionPeriodResponse {
    pub id: i64,
    pub name: String,
    pub admission_type: String,
    pub is_active: bool,
}

pub async fn create_admission_period(
    pool: &Pool<Postgres>,
    req: &CreateAdmissionPeriodRequest,
) -> Result<AdmissionPeriodResponse, String> {
    let row = sqlx::query_as::<_, (i64, String, String, bool)>(
        "INSERT INTO academic_schema.admission_periods
        (academic_year_id, name, grade_level_id, admission_type, registration_start_at, registration_end_at, verification_end_at, announcement_at, enrollment_deadline_at, created_by, updated_by)
        VALUES ($1,$2,$3,$4,$5::timestamptz,$6::timestamptz,$7::timestamptz,$8::timestamptz,$9::timestamptz,$10,$10)
        RETURNING id, name, admission_type, is_active")
        .bind(req.academic_year_id).bind(&req.name).bind(req.grade_level_id).bind(&req.admission_type)
        .bind(&req.registration_start_at).bind(&req.registration_end_at)
        .bind(&req.verification_end_at).bind(&req.announcement_at).bind(&req.enrollment_deadline_at)
        .bind(req.actor_user_id)
        .fetch_one(pool).await
        .map_err(|e| crate::tr!("academic.failed_create_admission_period", error = e.to_string()))?;
    Ok(AdmissionPeriodResponse {
        id: row.0,
        name: row.1,
        admission_type: row.2,
        is_active: row.3,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpsertAdmissionQuotaRequest {
    pub admission_period_id: i64,
    pub track: String,
    pub grade_level_id: Option<i32>,
    pub quota_total: i32,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdmissionQuotaResponse {
    pub id: i64,
    pub admission_period_id: i64,
    pub track: String,
    pub quota_total: i32,
    pub quota_used: i32,
}

pub async fn upsert_admission_quota(
    pool: &Pool<Postgres>,
    req: &UpsertAdmissionQuotaRequest,
) -> Result<AdmissionQuotaResponse, String> {
    let row = sqlx::query_as::<_, (i64,i64,String,i32,i32)>(
        "INSERT INTO academic_schema.admission_quotas (admission_period_id, track, grade_level_id, quota_total, created_by, updated_by)
         VALUES ($1,$2,$3,$4,$5,$5)
         ON CONFLICT (admission_period_id, track, grade_level_id)
         DO UPDATE SET quota_total = EXCLUDED.quota_total, updated_by = EXCLUDED.updated_by, updated_at = NOW()
         RETURNING id, admission_period_id, track, quota_total, quota_used")
        .bind(req.admission_period_id).bind(&req.track).bind(req.grade_level_id).bind(req.quota_total).bind(req.actor_user_id)
        .fetch_one(pool).await
        .map_err(|e| crate::tr!("academic.failed_upsert_admission_quota", error = e.to_string()))?;
    Ok(AdmissionQuotaResponse {
        id: row.0,
        admission_period_id: row.1,
        track: row.2,
        quota_total: row.3,
        quota_used: row.4,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdmissionDecisionRequest {
    pub status: String, // VERIFIED|ACCEPTED|REJECTED|EXPIRED|CANCELLED
    pub reason: Option<String>,
    pub actor_user_id: Option<i64>,
    pub enrollment_deadline_at: Option<String>,
}

pub async fn decide_admission(
    pool: &Pool<Postgres>,
    admission_id: i64,
    req: &AdmissionDecisionRequest,
) -> Result<AdmissionResponse, String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
    let current = sqlx::query_as::<_, AdmissionStatusRow>(
        "SELECT id, status FROM academic_schema.admissions WHERE id = $1 FOR UPDATE",
    )
    .bind(admission_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("academic.admission_not_found"))?;

    let row = sqlx::query_as::<_, AdmissionRow>(
        "UPDATE academic_schema.admissions
         SET status=$2, decision_reason=$3, verified_by=COALESCE($4, verified_by),
             verified_at=CASE WHEN $2 IN ('VERIFIED','ACCEPTED','REJECTED') THEN NOW() ELSE verified_at END,
             enrollment_deadline_at=COALESCE($5::timestamptz, enrollment_deadline_at),
             updated_by=$4, updated_at=NOW()
         WHERE id=$1 RETURNING id, registration_number, status")
        .bind(admission_id).bind(&req.status).bind(&req.reason).bind(req.actor_user_id).bind(&req.enrollment_deadline_at)
        .fetch_one(&mut *tx).await
        .map_err(|e| crate::tr!("academic.failed_update_admission_status", error = e.to_string()))?;

    sqlx::query("INSERT INTO academic_schema.admission_status_history (admission_id, from_status, to_status, reason, actor_user_id) VALUES ($1,$2,$3,$4,$5)")
        .bind(admission_id).bind(current.status).bind(&req.status).bind(&req.reason).bind(req.actor_user_id)
        .execute(&mut *tx).await
        .map_err(|e| crate::tr!("academic.failed_update_admission_status", error = e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
    Ok(AdmissionResponse {
        admission_id: row.id,
        registration_number: row.registration_number,
        status: row.status,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdmissionDocumentRequest {
    pub admission_id: i64,
    pub document_type: String,
    pub file_url: String,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdmissionDocumentResponse {
    pub id: i64,
    pub verification_status: String,
}

pub async fn add_admission_document(
    pool: &Pool<Postgres>,
    req: &AdmissionDocumentRequest,
) -> Result<AdmissionDocumentResponse, String> {
    let row = sqlx::query_as::<_, (i64, String)>(
        "INSERT INTO academic_schema.admission_documents (admission_id, document_type, file_url, created_by, updated_by)
         VALUES ($1,$2,$3,$4,$4) RETURNING id, verification_status")
        .bind(req.admission_id).bind(&req.document_type).bind(&req.file_url).bind(req.actor_user_id)
        .fetch_one(pool).await
        .map_err(|e| crate::tr!("academic.failed_add_admission_document", error = e.to_string()))?;
    Ok(AdmissionDocumentResponse {
        id: row.0,
        verification_status: row.1,
    })
}

// -----------------------------------------------------------------------------
// Transfer / mutasi masuk
// -----------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateTransferRequest {
    pub admission_id: Option<i64>,
    pub origin_school_name: String,
    pub origin_nisn: Option<String>,
    pub transfer_date: Option<String>,
    pub target_academic_year_id: i64,
    pub target_academic_term_id: Option<i64>,
    pub target_grade_level_id: Option<i32>,
    pub target_class_room_id: Option<i64>,
    pub notes: Option<String>,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TransferResponse {
    pub id: i64,
    pub status: String,
}

pub async fn create_transfer(
    pool: &Pool<Postgres>,
    req: &CreateTransferRequest,
) -> Result<TransferResponse, String> {
    let row = sqlx::query_as::<_, (i64, String)>(
        "INSERT INTO academic_schema.student_transfers
         (admission_id, origin_school_name, origin_nisn, transfer_date, target_academic_year_id, target_academic_term_id, target_grade_level_id, target_class_room_id, notes, created_by, updated_by)
         VALUES ($1,$2,$3,$4::date,$5,$6,$7,$8,$9,$10,$10) RETURNING id, status")
        .bind(req.admission_id).bind(&req.origin_school_name).bind(&req.origin_nisn).bind(&req.transfer_date)
        .bind(req.target_academic_year_id).bind(req.target_academic_term_id).bind(req.target_grade_level_id).bind(req.target_class_room_id)
        .bind(&req.notes).bind(req.actor_user_id)
        .fetch_one(pool).await
        .map_err(|e| crate::tr!("academic.failed_create_transfer", error = e.to_string()))?;
    Ok(TransferResponse {
        id: row.0,
        status: row.1,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TransferGradeConversionRequest {
    pub transfer_id: i64,
    pub subject_id: i64,
    pub source_score: Option<f64>,
    pub converted_score: f64,
    pub source_term_name: Option<String>,
    pub notes: Option<String>,
    pub actor_user_id: Option<i64>,
}

pub async fn add_transfer_grade_conversion(
    pool: &Pool<Postgres>,
    req: &TransferGradeConversionRequest,
) -> Result<i64, String> {
    let row = sqlx::query_as::<_, (i64,)>(
        "INSERT INTO academic_schema.transfer_grade_conversions
         (transfer_id, subject_id, source_score, converted_score, source_term_name, notes, created_by, updated_by)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$7)
         ON CONFLICT (transfer_id, subject_id, source_term_name)
         DO UPDATE SET source_score=EXCLUDED.source_score, converted_score=EXCLUDED.converted_score, notes=EXCLUDED.notes, updated_by=EXCLUDED.updated_by, updated_at=NOW()
         RETURNING id")
        .bind(req.transfer_id).bind(req.subject_id).bind(req.source_score).bind(req.converted_score)
        .bind(&req.source_term_name).bind(&req.notes).bind(req.actor_user_id)
        .fetch_one(pool).await
        .map_err(|e| crate::tr!("academic.failed_add_transfer_grade_conversion", error = e.to_string()))?;
    Ok(row.0)
}

// -----------------------------------------------------------------------------
// Teacher recruitment / onboarding
// -----------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateTeacherVacancyRequest {
    pub academic_year_id: i64,
    pub subject_id: Option<i64>,
    pub grade_level_id: Option<i32>,
    pub position_title: String,
    pub employment_type: String,
    pub quota: i32,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TeacherVacancyResponse {
    pub id: i64,
    pub status: String,
}

pub async fn create_teacher_vacancy(
    pool: &Pool<Postgres>,
    req: &CreateTeacherVacancyRequest,
) -> Result<TeacherVacancyResponse, String> {
    let row = sqlx::query_as::<_, (i64,String)>(
        "INSERT INTO academic_schema.teacher_vacancies (academic_year_id, subject_id, grade_level_id, position_title, employment_type, quota, status, opened_at, created_by, updated_by)
         VALUES ($1,$2,$3,$4,$5,$6,'OPEN',NOW(),$7,$7) RETURNING id,status")
        .bind(req.academic_year_id).bind(req.subject_id).bind(req.grade_level_id).bind(&req.position_title).bind(&req.employment_type).bind(req.quota).bind(req.actor_user_id)
        .fetch_one(pool).await
        .map_err(|e| crate::tr!("academic.failed_create_teacher_vacancy", error = e.to_string()))?;
    Ok(TeacherVacancyResponse {
        id: row.0,
        status: row.1,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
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
    pub years_experience: i16,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TeacherApplicationResponse {
    pub id: i64,
    pub status: String,
}

pub async fn create_teacher_application(
    pool: &Pool<Postgres>,
    req: &CreateTeacherApplicationRequest,
) -> Result<TeacherApplicationResponse, String> {
    let row = sqlx::query_as::<_, (i64,String)>(
        "INSERT INTO academic_schema.teacher_applications
         (vacancy_id, applicant_user_id, full_name, email, phone, nip, nuptk, education_level, major, years_experience, created_by, updated_by)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$11) RETURNING id,status")
        .bind(req.vacancy_id).bind(req.applicant_user_id).bind(&req.full_name).bind(&req.email).bind(&req.phone)
        .bind(&req.nip).bind(&req.nuptk).bind(&req.education_level).bind(&req.major).bind(req.years_experience).bind(req.actor_user_id)
        .fetch_one(pool).await
        .map_err(|e| crate::tr!("academic.failed_create_teacher_application", error = e.to_string()))?;
    Ok(TeacherApplicationResponse {
        id: row.0,
        status: row.1,
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TeacherApplicationDecisionRequest {
    pub status: String, // SCREENING|INTERVIEW|OFFERED|ACCEPTED|REJECTED|ONBOARDED
    pub reason: Option<String>,
    pub actor_user_id: Option<i64>,
}

pub async fn decide_teacher_application(
    pool: &Pool<Postgres>,
    app_id: i64,
    req: &TeacherApplicationDecisionRequest,
) -> Result<TeacherApplicationResponse, String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
    let current = sqlx::query_as::<_, (String,)>(
        "SELECT status FROM academic_schema.teacher_applications WHERE id=$1 FOR UPDATE",
    )
    .bind(app_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("academic.teacher_application_not_found"))?;
    let row = sqlx::query_as::<_, (i64,String)>(
        "UPDATE academic_schema.teacher_applications SET status=$2, notes=COALESCE($3, notes), decided_by=$4, decided_at=NOW(), updated_by=$4, updated_at=NOW() WHERE id=$1 RETURNING id,status")
        .bind(app_id).bind(&req.status).bind(&req.reason).bind(req.actor_user_id)
        .fetch_one(&mut *tx).await
        .map_err(|e| crate::tr!("academic.failed_update_teacher_application", error = e.to_string()))?;
    sqlx::query("INSERT INTO academic_schema.teacher_application_status_history (teacher_application_id, from_status, to_status, reason, actor_user_id) VALUES ($1,$2,$3,$4,$5)")
        .bind(app_id).bind(current.0).bind(&req.status).bind(&req.reason).bind(req.actor_user_id)
        .execute(&mut *tx).await
        .map_err(|e| crate::tr!("academic.failed_update_teacher_application", error = e.to_string()))?;
    tx.commit()
        .await
        .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?;
    Ok(TeacherApplicationResponse {
        id: row.0,
        status: row.1,
    })
}

#[derive(sqlx::FromRow)]
struct AdmissionRow {
    id: i64,
    registration_number: String,
    status: String,
}

#[derive(sqlx::FromRow)]
struct AdmissionStatusRow {
    #[allow(dead_code)]
    id: i64,
    status: String,
}

#[derive(sqlx::FromRow)]
struct StudentInsertRow {
    id: i64,
    nis: String,
}

#[derive(sqlx::FromRow)]
struct IdRow {
    id: i64,
}

#[derive(sqlx::FromRow)]
struct StudentDetailRow {
    id: i64,
    nis: String,
    nisn: Option<String>,
    full_name: String,
    gender: String,
    birth_place: Option<String>,
    birth_date: String,
    religion: Option<String>,
    address: Option<String>,
    guardian_name: Option<String>,
    guardian_phone: Option<String>,
    current_status: String,
    graduated_at: Option<String>,
    certificate_number: Option<String>,
    registration_number: Option<String>,
    entry_year_name: Option<String>,
    graduation_year_name: Option<String>,
}

#[derive(sqlx::FromRow)]
struct TermReportRow {
    id: i64,
    average_score: Option<f64>,
    class_rank: Option<i16>,
    attendance_sick: i16,
    attendance_permit: i16,
    attendance_absent: i16,
    homeroom_notes: Option<String>,
    final_decision: String,
    is_published: bool,
    term_name: String,
    academic_year_name: String,
}

/// Term report response
#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct TermReportResponse {
    pub id: i64,
    pub average_score: Option<f64>,
    pub class_rank: Option<i32>,
    pub attendance_sick: i32,
    pub attendance_permit: i32,
    pub attendance_absent: i32,
    pub homeroom_notes: Option<String>,
    pub final_decision: String,
    pub is_published: bool,
    pub term_name: String,
    pub academic_year: String,
}
