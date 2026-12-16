#[derive(sqlx::FromRow)]
pub struct AdmissionRow {
    pub id: i64,
    pub registration_number: String,
    pub status: String,
}

#[derive(sqlx::FromRow)]
pub struct AdmissionStatusRow {
    #[allow(dead_code)]
    pub id: i64,
    pub status: String,
}

#[derive(sqlx::FromRow)]
pub struct StudentInsertRow {
    pub id: i64,
    pub nis: String,
}

#[derive(sqlx::FromRow)]
pub struct IdRow {
    pub id: i64,
}

#[derive(sqlx::FromRow)]
pub struct StudentDetailRow {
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

#[derive(sqlx::FromRow)]
pub struct TermReportRow {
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
