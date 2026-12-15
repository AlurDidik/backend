/// Academic Service for academic_schema
/// Handles PPDB, students, teachers, grades, reports, and academic operations

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use sqlx::{Pool, Postgres};
use uuid::Uuid;

/// Request body for student registration (PPDB)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterAdmission {
    pub academic_year_id: i64,
    pub full_name: String,
    pub gender: String, // 'L' or 'P'
    pub birth_place: String,
    pub birth_date: String, // YYYY-MM-DD
    pub religion: String,
    pub previous_school: String,
    pub admission_track: String, // ZONASI, PRESTASI, AFIRMASI, PERPINDAHAN, REGULER
    pub is_twin: bool,
    pub sibling_group_id: Option<String>,
    pub criteria_scores: serde_json::Value,
}

/// Response for admission creation
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdmissionResponse {
    pub admission_id: i64,
    pub registration_number: String,
    pub status: String,
}

/// Create new admission (PPDB)
pub async fn create_admission(
    pool: &Pool<Postgres>,
    data: &RegisterAdmission,
    applicant_user_id: i64,
) -> Result<AdmissionResponse, String> {
    let short_uuid = Uuid::new_v4().simple().to_string();
    let registration_number = format!("REG-{}", &short_uuid[..8].to_uppercase());

    let result = sqlx::query_as::<_, AdmissionRow>(
        "INSERT INTO academic_schema.admissions (
            applicant_user_id, registration_number, academic_year_id, full_name, gender, religion,
            birth_place, birth_date, previous_school, admission_track,
            is_twin, sibling_group_id, criteria_scores, status
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8::DATE, $9, $10, $11, $12, $13, 'PENDING')
        RETURNING id, registration_number, status",
    )
    .bind(applicant_user_id)
    .bind(&registration_number)
    .bind(data.academic_year_id)
    .bind(&data.full_name)
    .bind(&data.gender)
    .bind(&data.religion)
    .bind(&data.birth_place)
    .bind(&data.birth_date)
    .bind(&data.previous_school)
    .bind(&data.admission_track)
    .bind(data.is_twin)
    .bind(&data.sibling_group_id)
    .bind(&data.criteria_scores)
    .fetch_one(pool)
    .await
    .map_err(|e| crate::tr!("academic.failed_create_admission", error = e.to_string()))?;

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
}

/// Response for student enrollment
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EnrollmentResponse {
    pub enrollment_id: i64,
    pub nis: String,
    pub student_id: i64,
}

/// Enroll student using admission data
pub async fn enroll_student(
    pool: &Pool<Postgres>,
    data: &EnrollStudent,
) -> Result<EnrollmentResponse, String> {
    // First verify admission exists and is ACCEPTED or ENROLLED status
    let admission = sqlx::query_as::<_, AdmissionStatusRow>(
        "SELECT id, status FROM academic_schema.admissions WHERE id = $1",
    )
    .bind(data.admission_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| crate::tr!("academic.query_error", error = e.to_string()))?
    .ok_or_else(|| crate::tr!("academic.admission_not_found"))?;

    if admission.status != "ACCEPTED" && admission.status != "ENROLLED" {
        return Err(crate::tr!("academic.admission_must_be_accepted"));
    }

    // Create student record linked to admission
    let nis = format!("NIS-{:06}", data.admission_id);

    let student = sqlx::query_as::<_, StudentInsertRow>(
        "INSERT INTO academic_schema.students (
            user_id, guardian_user_id, admission_id, nis, nisn,
            full_name, gender, birth_place, birth_date, religion,
            current_status, entry_year_id, graduation_year_id
        ) SELECT
            applicant_user_id, NULL, $1, $2, NULL,
            full_name, gender, birth_place, birth_date, religion,
            'ACTIVE', academic_year_id, NULL
        FROM academic_schema.admissions WHERE id = $1
        RETURNING id, nis",
    )
    .bind(data.admission_id)
    .bind(&nis)
    .fetch_one(pool)
    .await
    .map_err(|e| crate::tr!("academic.failed_enroll_student", error = e.to_string()))?;

    // Create class enrollment
    let class_enrollment = sqlx::query_as::<_, IdRow>(
        "INSERT INTO academic_schema.student_class_enrollments (
            student_id, class_room_id, academic_year_id, placement_method
        ) VALUES ($1, $2, $3, 'AUTO_CRITERIA')
        RETURNING id",
    )
    .bind(student.id)
    .bind(data.class_room_id)
    .bind(data.academic_year_id)
    .fetch_one(pool)
    .await
    .map_err(|e| crate::tr!("academic.failed_create_class_enrollment", error = e.to_string()))?;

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
