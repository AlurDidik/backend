-- ============================================================================
-- MIGRATION: Create academic_schema tables
-- ============================================================================
-- Menyediakan operasional akademik: PPDB, siswa, guru, kelas, nilai, rapor

-- Create schema if not exists
CREATE SCHEMA IF NOT EXISTS academic_schema;

-- Table: academic_schema.academic_years
CREATE TABLE IF NOT EXISTS academic_schema.academic_years (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(20) NOT NULL UNIQUE,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    term_system VARCHAR(20) NOT NULL CHECK (term_system IN ('SEMESTER', 'CATURWULAN')),
    is_active BOOLEAN NOT NULL DEFAULT FALSE,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (start_date <= end_date)
);

-- Trigger helper for updated_at timestamps
CREATE OR REPLACE FUNCTION academic_schema.set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Table: academic_schema.academic_terms
CREATE TABLE IF NOT EXISTS academic_schema.academic_terms (
    id BIGSERIAL PRIMARY KEY,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id) ON DELETE CASCADE,
    name VARCHAR(50) NOT NULL,
    sequence_number SMALLINT NOT NULL,
    is_final_term BOOLEAN NOT NULL DEFAULT FALSE,
    is_active BOOLEAN NOT NULL DEFAULT FALSE,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (academic_year_id, sequence_number),
    UNIQUE (academic_year_id, name),
    CHECK (start_date <= end_date)
);

-- Table: academic_schema.admissions
CREATE TABLE IF NOT EXISTS academic_schema.admissions (
    id BIGSERIAL PRIMARY KEY,
    applicant_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    registration_number VARCHAR(30) NOT NULL UNIQUE,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    full_name VARCHAR(150) NOT NULL,
    gender CHAR(1) NOT NULL CHECK (gender IN ('L', 'P')),
    religion VARCHAR(30),
    birth_place VARCHAR(100),
    birth_date DATE NOT NULL,
    previous_school VARCHAR(150),
    admission_track VARCHAR(30) NOT NULL CHECK (admission_track IN ('ZONASI', 'PRESTASI', 'AFIRMASI', 'PERPINDAHAN', 'REGULER')),
    is_twin BOOLEAN NOT NULL DEFAULT FALSE,
    sibling_group_id VARCHAR(50),
    criteria_scores JSONB NOT NULL DEFAULT '{}'::JSONB,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'VERIFIED', 'ACCEPTED', 'REJECTED', 'ENROLLED')),
    notes TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: academic_schema.students
CREATE TABLE IF NOT EXISTS academic_schema.students (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT UNIQUE REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    guardian_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    admission_id BIGINT UNIQUE REFERENCES academic_schema.admissions(id),
    nis VARCHAR(30) NOT NULL UNIQUE,
    nisn VARCHAR(20) UNIQUE,
    full_name VARCHAR(150) NOT NULL,
    gender CHAR(1) NOT NULL CHECK (gender IN ('L', 'P')),
    birth_place VARCHAR(100),
    birth_date DATE NOT NULL,
    religion VARCHAR(30),
    address TEXT,
    guardian_name VARCHAR(150),
    guardian_phone VARCHAR(30),
    is_twin BOOLEAN NOT NULL DEFAULT FALSE,
    sibling_group_id VARCHAR(50),
    entry_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    graduation_year_id BIGINT REFERENCES academic_schema.academic_years(id),
    current_status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE'
        CHECK (current_status IN ('ACTIVE', 'GRADUATED', 'TRANSFERRED', 'DROPPED_OUT')),
    graduated_at DATE,
    certificate_number VARCHAR(100) UNIQUE,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: academic_schema.teachers
CREATE TABLE IF NOT EXISTS academic_schema.teachers (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT UNIQUE REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    nip VARCHAR(30) UNIQUE,
    nuptk VARCHAR(30) UNIQUE,
    full_name VARCHAR(150) NOT NULL,
    gender CHAR(1) CHECK (gender IN ('L', 'P')),
    email VARCHAR(120) UNIQUE,
    phone VARCHAR(30),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: academic_schema.grade_levels
CREATE TABLE IF NOT EXISTS academic_schema.grade_levels (
    id SMALLSERIAL PRIMARY KEY,
    level_order SMALLINT NOT NULL UNIQUE,
    name VARCHAR(30) NOT NULL UNIQUE,
    is_graduation_level BOOLEAN NOT NULL DEFAULT FALSE,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: academic_schema.class_rooms
CREATE TABLE IF NOT EXISTS academic_schema.class_rooms (
    id BIGSERIAL PRIMARY KEY,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    grade_level_id SMALLINT NOT NULL REFERENCES academic_schema.grade_levels(id),
    homeroom_teacher_id BIGINT REFERENCES academic_schema.teachers(id),
    name VARCHAR(50) NOT NULL,
    specialization VARCHAR(50),
    capacity SMALLINT NOT NULL DEFAULT 32,
    placement_criteria JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (academic_year_id, name)
);

-- Table: academic_schema.subjects
CREATE TABLE IF NOT EXISTS academic_schema.subjects (
    id BIGSERIAL PRIMARY KEY,
    code VARCHAR(20) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL,
    subject_group VARCHAR(50),
    minimum_passing_grade NUMERIC(5,2) NOT NULL DEFAULT 75.00,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: academic_schema.teaching_assignments
CREATE TABLE IF NOT EXISTS academic_schema.teaching_assignments (
    id BIGSERIAL PRIMARY KEY,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    class_room_id BIGINT NOT NULL REFERENCES academic_schema.class_rooms(id) ON DELETE CASCADE,
    subject_id BIGINT NOT NULL REFERENCES academic_schema.subjects(id),
    teacher_id BIGINT NOT NULL REFERENCES academic_schema.teachers(id),
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (academic_year_id, class_room_id, subject_id)
);

-- Table: academic_schema.student_class_enrollments
CREATE TABLE IF NOT EXISTS academic_schema.student_class_enrollments (
    id BIGSERIAL PRIMARY KEY,
    student_id BIGINT NOT NULL REFERENCES academic_schema.students(id) ON DELETE CASCADE,
    class_room_id BIGINT NOT NULL REFERENCES academic_schema.class_rooms(id) ON DELETE CASCADE,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    placement_method VARCHAR(30) NOT NULL DEFAULT 'AUTO_CRITERIA'
        CHECK (placement_method IN ('AUTO_CRITERIA', 'MANUAL', 'PROMOTION', 'RETENTION')),
    placement_metadata JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    enrolled_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (student_id, academic_year_id)
);

-- Table: academic_schema.grade_components
CREATE TABLE IF NOT EXISTS academic_schema.grade_components (
    id BIGSERIAL PRIMARY KEY,
    academic_term_id BIGINT NOT NULL REFERENCES academic_schema.academic_terms(id) ON DELETE CASCADE,
    teaching_assignment_id BIGINT NOT NULL REFERENCES academic_schema.teaching_assignments(id) ON DELETE CASCADE,
    name VARCHAR(80) NOT NULL,
    weight_percentage NUMERIC(5,2) NOT NULL CHECK (weight_percentage > 0 AND weight_percentage <= 100),
    max_score NUMERIC(5,2) NOT NULL DEFAULT 100.00,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: academic_schema.student_grades
CREATE TABLE IF NOT EXISTS academic_schema.student_grades (
    id BIGSERIAL PRIMARY KEY,
    grade_component_id BIGINT NOT NULL REFERENCES academic_schema.grade_components(id) ON DELETE CASCADE,
    student_enrollment_id BIGINT NOT NULL REFERENCES academic_schema.student_class_enrollments(id) ON DELETE CASCADE,
    score NUMERIC(5,2) NOT NULL CHECK (score >= 0),
    teacher_notes TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    graded_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (grade_component_id, student_enrollment_id)
);

-- Table: academic_schema.subject_term_summaries
CREATE TABLE IF NOT EXISTS academic_schema.subject_term_summaries (
    id BIGSERIAL PRIMARY KEY,
    academic_term_id BIGINT NOT NULL REFERENCES academic_schema.academic_terms(id),
    teaching_assignment_id BIGINT NOT NULL REFERENCES academic_schema.teaching_assignments(id),
    student_enrollment_id BIGINT NOT NULL REFERENCES academic_schema.student_class_enrollments(id) ON DELETE CASCADE,
    final_score NUMERIC(5,2) NOT NULL,
    predicate VARCHAR(5),
    is_passed BOOLEAN NOT NULL,
    narrative_description TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (academic_term_id, teaching_assignment_id, student_enrollment_id)
);

-- Table: academic_schema.student_term_reports
CREATE TABLE IF NOT EXISTS academic_schema.student_term_reports (
    id BIGSERIAL PRIMARY KEY,
    academic_term_id BIGINT NOT NULL REFERENCES academic_schema.academic_terms(id),
    student_enrollment_id BIGINT NOT NULL REFERENCES academic_schema.student_class_enrollments(id) ON DELETE CASCADE,
    average_score NUMERIC(5,2),
    class_rank SMALLINT,
    attendance_sick SMALLINT NOT NULL DEFAULT 0,
    attendance_permit SMALLINT NOT NULL DEFAULT 0,
    attendance_absent SMALLINT NOT NULL DEFAULT 0,
    homeroom_notes TEXT,
    final_decision VARCHAR(20) NOT NULL DEFAULT 'IN_PROGRESS'
        CHECK (final_decision IN ('IN_PROGRESS', 'PROMOTED', 'RETAINED', 'GRADUATED', 'NOT_GRADUATED')),
    next_grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
    decided_by_teacher_id BIGINT REFERENCES academic_schema.teachers(id),
    decided_at TIMESTAMPTZ,
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (academic_term_id, student_enrollment_id)
);

-- updated_at triggers
DROP TRIGGER IF EXISTS trg_academic_years_updated_at ON academic_schema.academic_years;
CREATE TRIGGER trg_academic_years_updated_at BEFORE UPDATE ON academic_schema.academic_years FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_academic_terms_updated_at ON academic_schema.academic_terms;
CREATE TRIGGER trg_academic_terms_updated_at BEFORE UPDATE ON academic_schema.academic_terms FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_admissions_updated_at ON academic_schema.admissions;
CREATE TRIGGER trg_admissions_updated_at BEFORE UPDATE ON academic_schema.admissions FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_students_updated_at ON academic_schema.students;
CREATE TRIGGER trg_students_updated_at BEFORE UPDATE ON academic_schema.students FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_teachers_updated_at ON academic_schema.teachers;
CREATE TRIGGER trg_teachers_updated_at BEFORE UPDATE ON academic_schema.teachers FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_grade_levels_updated_at ON academic_schema.grade_levels;
CREATE TRIGGER trg_grade_levels_updated_at BEFORE UPDATE ON academic_schema.grade_levels FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_class_rooms_updated_at ON academic_schema.class_rooms;
CREATE TRIGGER trg_class_rooms_updated_at BEFORE UPDATE ON academic_schema.class_rooms FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_subjects_updated_at ON academic_schema.subjects;
CREATE TRIGGER trg_subjects_updated_at BEFORE UPDATE ON academic_schema.subjects FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_teaching_assignments_updated_at ON academic_schema.teaching_assignments;
CREATE TRIGGER trg_teaching_assignments_updated_at BEFORE UPDATE ON academic_schema.teaching_assignments FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_student_class_enrollments_updated_at ON academic_schema.student_class_enrollments;
CREATE TRIGGER trg_student_class_enrollments_updated_at BEFORE UPDATE ON academic_schema.student_class_enrollments FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_grade_components_updated_at ON academic_schema.grade_components;
CREATE TRIGGER trg_grade_components_updated_at BEFORE UPDATE ON academic_schema.grade_components FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_student_grades_updated_at ON academic_schema.student_grades;
CREATE TRIGGER trg_student_grades_updated_at BEFORE UPDATE ON academic_schema.student_grades FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_subject_term_summaries_updated_at ON academic_schema.subject_term_summaries;
CREATE TRIGGER trg_subject_term_summaries_updated_at BEFORE UPDATE ON academic_schema.subject_term_summaries FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_student_term_reports_updated_at ON academic_schema.student_term_reports;
CREATE TRIGGER trg_student_term_reports_updated_at BEFORE UPDATE ON academic_schema.student_term_reports FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();


-- Audit actor columns (created_by/updated_by) for existing deployments
ALTER TABLE academic_schema.academic_years ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.academic_years ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.teachers ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.teachers ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.teaching_assignments ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.teaching_assignments ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.students ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.students ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.student_class_enrollments ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.student_class_enrollments ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.grade_components ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.grade_components ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.student_grades ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.student_grades ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.subject_term_summaries ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.subject_term_summaries ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.student_term_reports ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.student_term_reports ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.teachers ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.teachers ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.teaching_assignments ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.teaching_assignments ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.student_class_enrollments ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.student_class_enrollments ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.grade_components ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.grade_components ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.student_grades ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.student_grades ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.subject_term_summaries ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.subject_term_summaries ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.student_term_reports ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.student_term_reports ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

-- ============================================================================
-- ADMISSION PERIODS / QUOTAS / DOCUMENTS / STATUS HISTORY (PPDB & MUTASI)
-- ============================================================================

CREATE TABLE IF NOT EXISTS academic_schema.admission_periods (
    id BIGSERIAL PRIMARY KEY,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id) ON DELETE CASCADE,
    name VARCHAR(80) NOT NULL,
    grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
    admission_type VARCHAR(20) NOT NULL DEFAULT 'PPDB'
        CHECK (admission_type IN ('PPDB', 'TRANSFER')),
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

CREATE TABLE IF NOT EXISTS academic_schema.admission_status_history (
    id BIGSERIAL PRIMARY KEY,
    admission_id BIGINT NOT NULL REFERENCES academic_schema.admissions(id) ON DELETE CASCADE,
    from_status VARCHAR(20),
    to_status VARCHAR(20) NOT NULL CHECK (to_status IN ('PENDING', 'VERIFIED', 'ACCEPTED', 'REJECTED', 'ENROLLED', 'EXPIRED', 'CANCELLED')),
    reason TEXT,
    actor_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Extend admissions for period/track validation and transfer handling
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS admission_period_id BIGINT REFERENCES academic_schema.admission_periods(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS target_grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id);
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS target_class_room_id BIGINT REFERENCES academic_schema.class_rooms(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS nisn VARCHAR(20);
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS national_id VARCHAR(30);
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS submitted_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS verified_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS verified_at TIMESTAMPTZ;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS decision_reason TEXT;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS enrollment_deadline_at TIMESTAMPTZ;
ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS enrolled_at TIMESTAMPTZ;

-- Transfer/mutasi support (mid-year)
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

-- Teacher recruitment / onboarding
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
    status VARCHAR(20) NOT NULL DEFAULT 'OPEN'
        CHECK (status IN ('DRAFT', 'OPEN', 'CLOSED', 'FILLED')),
    opened_at TIMESTAMPTZ,
    closed_at TIMESTAMPTZ,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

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

CREATE TABLE IF NOT EXISTS academic_schema.teacher_application_status_history (
    id BIGSERIAL PRIMARY KEY,
    teacher_application_id BIGINT NOT NULL REFERENCES academic_schema.teacher_applications(id) ON DELETE CASCADE,
    from_status VARCHAR(20),
    to_status VARCHAR(20) NOT NULL,
    reason TEXT,
    actor_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

DROP TRIGGER IF EXISTS trg_admission_periods_updated_at ON academic_schema.admission_periods;
CREATE TRIGGER trg_admission_periods_updated_at BEFORE UPDATE ON academic_schema.admission_periods FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_admission_quotas_updated_at ON academic_schema.admission_quotas;
CREATE TRIGGER trg_admission_quotas_updated_at BEFORE UPDATE ON academic_schema.admission_quotas FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_admission_documents_updated_at ON academic_schema.admission_documents;
CREATE TRIGGER trg_admission_documents_updated_at BEFORE UPDATE ON academic_schema.admission_documents FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_student_transfers_updated_at ON academic_schema.student_transfers;
CREATE TRIGGER trg_student_transfers_updated_at BEFORE UPDATE ON academic_schema.student_transfers FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_transfer_grade_conversions_updated_at ON academic_schema.transfer_grade_conversions;
CREATE TRIGGER trg_transfer_grade_conversions_updated_at BEFORE UPDATE ON academic_schema.transfer_grade_conversions FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_teacher_vacancies_updated_at ON academic_schema.teacher_vacancies;
CREATE TRIGGER trg_teacher_vacancies_updated_at BEFORE UPDATE ON academic_schema.teacher_vacancies FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();
DROP TRIGGER IF EXISTS trg_teacher_applications_updated_at ON academic_schema.teacher_applications;
CREATE TRIGGER trg_teacher_applications_updated_at BEFORE UPDATE ON academic_schema.teacher_applications FOR EACH ROW EXECUTE FUNCTION academic_schema.set_updated_at();

-- Indexes for academic_schema
-- Admission / transfer / recruitment indexes
CREATE UNIQUE INDEX IF NOT EXISTS uq_admissions_year_identity
    ON academic_schema.admissions(academic_year_id, LOWER(full_name), birth_date)
    WHERE status NOT IN ('REJECTED','CANCELLED','EXPIRED');
CREATE INDEX IF NOT EXISTS idx_admissions_period_status ON academic_schema.admissions(admission_period_id, status);
CREATE INDEX IF NOT EXISTS idx_admissions_nisn ON academic_schema.admissions(nisn) WHERE nisn IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_admission_periods_year_active ON academic_schema.admission_periods(academic_year_id, is_active, admission_type);
CREATE INDEX IF NOT EXISTS idx_admission_quotas_period_track ON academic_schema.admission_quotas(admission_period_id, track);
CREATE INDEX IF NOT EXISTS idx_admission_docs_admission_status ON academic_schema.admission_documents(admission_id, verification_status);
CREATE INDEX IF NOT EXISTS idx_admission_status_history_admission ON academic_schema.admission_status_history(admission_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_student_transfers_target_year ON academic_schema.student_transfers(target_academic_year_id, status);
CREATE INDEX IF NOT EXISTS idx_transfer_grade_conversions_transfer ON academic_schema.transfer_grade_conversions(transfer_id);
CREATE INDEX IF NOT EXISTS idx_teacher_vacancies_year_status ON academic_schema.teacher_vacancies(academic_year_id, status);
CREATE INDEX IF NOT EXISTS idx_teacher_applications_vacancy_status ON academic_schema.teacher_applications(vacancy_id, status);
CREATE INDEX IF NOT EXISTS idx_teacher_app_status_history_app ON academic_schema.teacher_application_status_history(teacher_application_id, created_at DESC);


-- Audit actor indexes (selective)
CREATE INDEX IF NOT EXISTS idx_academic_admissions_created_by ON academic_schema.admissions(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_admissions_updated_by ON academic_schema.admissions(updated_by) WHERE updated_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_students_created_by ON academic_schema.students(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_students_updated_by ON academic_schema.students(updated_by) WHERE updated_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_enrollments_created_by ON academic_schema.student_class_enrollments(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_student_grades_created_by ON academic_schema.student_grades(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_term_reports_created_by ON academic_schema.student_term_reports(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_term_reports_updated_by ON academic_schema.student_term_reports(updated_by) WHERE updated_by IS NOT NULL;

-- Admissions / student lookup
CREATE INDEX IF NOT EXISTS idx_academic_admissions_year_status
    ON academic_schema.admissions(academic_year_id, status);
CREATE INDEX IF NOT EXISTS idx_academic_admissions_applicant_user
    ON academic_schema.admissions(applicant_user_id) WHERE applicant_user_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_admissions_sibling
    ON academic_schema.admissions(sibling_group_id) WHERE sibling_group_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_academic_students_entry_year
    ON academic_schema.students(entry_year_id);
CREATE INDEX IF NOT EXISTS idx_academic_students_graduation_year
    ON academic_schema.students(graduation_year_id) WHERE graduation_year_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_students_guardian_user
    ON academic_schema.students(guardian_user_id) WHERE guardian_user_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_academic_students_status
    ON academic_schema.students(current_status);
CREATE INDEX IF NOT EXISTS idx_academic_students_sibling
    ON academic_schema.students(sibling_group_id) WHERE sibling_group_id IS NOT NULL;

-- Class/assignment/enrollment paths
CREATE INDEX IF NOT EXISTS idx_academic_class_rooms_year_grade
    ON academic_schema.class_rooms(academic_year_id, grade_level_id);
CREATE INDEX IF NOT EXISTS idx_academic_class_rooms_homeroom_teacher
    ON academic_schema.class_rooms(homeroom_teacher_id) WHERE homeroom_teacher_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_academic_teaching_assignments_teacher_year
    ON academic_schema.teaching_assignments(teacher_id, academic_year_id);
CREATE INDEX IF NOT EXISTS idx_academic_teaching_assignments_class
    ON academic_schema.teaching_assignments(class_room_id);
CREATE INDEX IF NOT EXISTS idx_academic_teaching_assignments_subject
    ON academic_schema.teaching_assignments(subject_id);

CREATE INDEX IF NOT EXISTS idx_academic_enrollments_year_class
    ON academic_schema.student_class_enrollments(academic_year_id, class_room_id);

-- Grading/reporting hot paths
CREATE INDEX IF NOT EXISTS idx_academic_grade_components_term_assignment
    ON academic_schema.grade_components(academic_term_id, teaching_assignment_id);
CREATE INDEX IF NOT EXISTS idx_academic_grade_components_assignment
    ON academic_schema.grade_components(teaching_assignment_id);

CREATE INDEX IF NOT EXISTS idx_academic_student_grades_enrollment
    ON academic_schema.student_grades(student_enrollment_id);
CREATE INDEX IF NOT EXISTS idx_academic_student_grades_component
    ON academic_schema.student_grades(grade_component_id);

CREATE INDEX IF NOT EXISTS idx_academic_subject_summaries_enrollment
    ON academic_schema.subject_term_summaries(student_enrollment_id, academic_term_id);
CREATE INDEX IF NOT EXISTS idx_academic_subject_summaries_term
    ON academic_schema.subject_term_summaries(academic_term_id);
CREATE INDEX IF NOT EXISTS idx_academic_subject_summaries_assignment
    ON academic_schema.subject_term_summaries(teaching_assignment_id);

CREATE INDEX IF NOT EXISTS idx_academic_term_reports_enrollment_term
    ON academic_schema.student_term_reports(student_enrollment_id, academic_term_id);
CREATE INDEX IF NOT EXISTS idx_academic_term_reports_term
    ON academic_schema.student_term_reports(academic_term_id);
CREATE INDEX IF NOT EXISTS idx_academic_term_reports_decider
    ON academic_schema.student_term_reports(decided_by_teacher_id) WHERE decided_by_teacher_id IS NOT NULL;