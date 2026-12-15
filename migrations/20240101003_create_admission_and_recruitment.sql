-- ============================================================================
-- MIGRATION: Admission periods/quotas/documents, transfers & teacher recruitment
-- ============================================================================

-- 1. Admission periods (PPDB & TRANSFER per academic year)
CREATE TABLE IF NOT EXISTS academic_schema.admission_periods (
    id BIGSERIAL PRIMARY KEY,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id) ON DELETE CASCADE,
    name VARCHAR(80) NOT NULL,
    grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
    admission_type VARCHAR(20) NOT NULL DEFAULT 'PPDB' CHECK (admission_type IN ('PPDB', 'TRANSFER')),
    registration_start_at TIMESTAMPTZ NOT NULL,
    registration_end_at TIMESTAMPTZ NOT NULL,
    verification_end_at TIMESTAMPTZ,
    announcement_at TIMESTAMPTZ,
    enrollment_deadline_at TIMESTAMPTZ,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (registration_start_at <= registration_end_at),
    UNIQUE (academic_year_id, name, admission_type)
);

-- 2. Admission quotas per period, track & grade level
CREATE TABLE IF NOT EXISTS academic_schema.admission_quotas (
    id BIGSERIAL PRIMARY KEY,
    admission_period_id BIGINT NOT NULL REFERENCES academic_schema.admission_periods(id) ON DELETE CASCADE,
    track VARCHAR(30) NOT NULL CHECK (track IN ('ZONASI', 'PRESTASI', 'AFIRMASI', 'PERPINDAHAN', 'REGULER')),
    grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
    quota_total INT NOT NULL CHECK (quota_total >= 0),
    quota_used INT NOT NULL DEFAULT 0 CHECK (quota_used >= 0),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (admission_period_id, track, grade_level_id)
);

-- 3. Admission documents
CREATE TABLE IF NOT EXISTS academic_schema.admission_documents (
    id BIGSERIAL PRIMARY KEY,
    admission_id BIGINT NOT NULL REFERENCES academic_schema.admissions(id) ON DELETE CASCADE,
    document_type VARCHAR(60) NOT NULL,
    file_url TEXT NOT NULL,
    verification_status VARCHAR(20) NOT NULL DEFAULT 'PENDING'
        CHECK (verification_status IN ('PENDING', 'VERIFIED', 'REJECTED')),
    verified_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    verified_at TIMESTAMPTZ,
    notes TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 4. Admission status history (audit trail)
CREATE TABLE IF NOT EXISTS academic_schema.admission_status_history (
    id BIGSERIAL PRIMARY KEY,
    admission_id BIGINT NOT NULL REFERENCES academic_schema.admissions(id) ON DELETE CASCADE,
    from_status VARCHAR(20),
    to_status VARCHAR(20) NOT NULL,
    reason TEXT,
    actor_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5. Enhance admissions table
ALTER TABLE academic_schema.admissions
    ADD COLUMN IF NOT EXISTS admission_period_id BIGINT REFERENCES academic_schema.admission_periods(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS target_grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
    ADD COLUMN IF NOT EXISTS target_class_room_id BIGINT REFERENCES academic_schema.class_rooms(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS nisn VARCHAR(20),
    ADD COLUMN IF NOT EXISTS national_id VARCHAR(30),
    ADD COLUMN IF NOT EXISTS submitted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ADD COLUMN IF NOT EXISTS verified_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS verified_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS decision_reason TEXT,
    ADD COLUMN IF NOT EXISTS enrollment_deadline_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS enrolled_at TIMESTAMPTZ;

-- 6. Student transfers (mutasi masuk)
CREATE TABLE IF NOT EXISTS academic_schema.student_transfers (
    id BIGSERIAL PRIMARY KEY,
    admission_id BIGINT UNIQUE REFERENCES academic_schema.admissions(id) ON DELETE SET NULL,
    student_id BIGINT REFERENCES academic_schema.students(id) ON DELETE SET NULL,
    origin_school_name VARCHAR(150) NOT NULL,
    origin_nisn VARCHAR(20),
    transfer_date DATE,
    target_academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    target_academic_term_id BIGINT REFERENCES academic_schema.academic_terms(id),
    target_grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
    target_class_room_id BIGINT REFERENCES academic_schema.class_rooms(id),
    documents_verified BOOLEAN NOT NULL DEFAULT FALSE,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'VERIFIED', 'ACCEPTED', 'REJECTED', 'ENROLLED')),
    notes TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 7. Transfer grade conversions (penyetaraan nilai rapor sekolah asal)
CREATE TABLE IF NOT EXISTS academic_schema.transfer_grade_conversions (
    id BIGSERIAL PRIMARY KEY,
    transfer_id BIGINT NOT NULL REFERENCES academic_schema.student_transfers(id) ON DELETE CASCADE,
    subject_id BIGINT NOT NULL REFERENCES academic_schema.subjects(id),
    source_score NUMERIC(5,2),
    converted_score NUMERIC(5,2) NOT NULL,
    source_term_name VARCHAR(50),
    notes TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (transfer_id, subject_id, source_term_name)
);

-- 8. Teacher vacancies
CREATE TABLE IF NOT EXISTS academic_schema.teacher_vacancies (
    id BIGSERIAL PRIMARY KEY,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    subject_id BIGINT REFERENCES academic_schema.subjects(id),
    grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
    position_title VARCHAR(120) NOT NULL,
    employment_type VARCHAR(20) NOT NULL DEFAULT 'CONTRACT'
        CHECK (employment_type IN ('PERMANENT', 'CONTRACT', 'GUEST', 'HONORARY')),
    quota INT NOT NULL DEFAULT 1 CHECK (quota > 0),
    required_documents JSONB NOT NULL DEFAULT '[]'::JSONB,
    status VARCHAR(20) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('DRAFT', 'OPEN', 'CLOSED', 'FILLED')),
    opened_at TIMESTAMPTZ,
    closed_at TIMESTAMPTZ,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 9. Teacher applications
CREATE TABLE IF NOT EXISTS academic_schema.teacher_applications (
    id BIGSERIAL PRIMARY KEY,
    vacancy_id BIGINT NOT NULL REFERENCES academic_schema.teacher_vacancies(id) ON DELETE CASCADE,
    applicant_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    full_name VARCHAR(150) NOT NULL,
    email VARCHAR(120),
    phone VARCHAR(30),
    nip VARCHAR(30),
    nuptk VARCHAR(30),
    education_level VARCHAR(80),
    major VARCHAR(120),
    years_experience SMALLINT NOT NULL DEFAULT 0,
    documents JSONB NOT NULL DEFAULT '[]'::JSONB,
    status VARCHAR(20) NOT NULL DEFAULT 'APPLIED'
        CHECK (status IN ('APPLIED', 'SCREENING', 'INTERVIEW', 'OFFERED', 'ACCEPTED', 'REJECTED', 'ONBOARDED')),
    notes TEXT,
    decided_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    decided_at TIMESTAMPTZ,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 10. Teacher application status history
CREATE TABLE IF NOT EXISTS academic_schema.teacher_application_status_history (
    id BIGSERIAL PRIMARY KEY,
    teacher_application_id BIGINT NOT NULL REFERENCES academic_schema.teacher_applications(id) ON DELETE CASCADE,
    from_status VARCHAR(20),
    to_status VARCHAR(20) NOT NULL,
    reason TEXT,
    actor_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_admissions_period_status
    ON academic_schema.admissions(admission_period_id, status);
CREATE INDEX IF NOT EXISTS idx_admission_quotas_period_track
    ON academic_schema.admission_quotas(admission_period_id, track);
CREATE INDEX IF NOT EXISTS idx_admission_docs_admission_status
    ON academic_schema.admission_documents(admission_id, verification_status);
CREATE INDEX IF NOT EXISTS idx_student_transfers_target_year
    ON academic_schema.student_transfers(target_academic_year_id, status);
CREATE INDEX IF NOT EXISTS idx_teacher_vacancies_year_status
    ON academic_schema.teacher_vacancies(academic_year_id, status);
CREATE INDEX IF NOT EXISTS idx_teacher_applications_vacancy_status
    ON academic_schema.teacher_applications(vacancy_id, status);
