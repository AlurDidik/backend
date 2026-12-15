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
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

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
    UNIQUE (academic_year_id, sequence_number)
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
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: academic_schema.grade_levels
CREATE TABLE IF NOT EXISTS academic_schema.grade_levels (
    id SMALLSERIAL PRIMARY KEY,
    level_order SMALLINT NOT NULL UNIQUE,
    name VARCHAR(30) NOT NULL UNIQUE,
    is_graduation_level BOOLEAN NOT NULL DEFAULT FALSE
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
    UNIQUE (academic_year_id, name)
);

-- Table: academic_schema.subjects
CREATE TABLE IF NOT EXISTS academic_schema.subjects (
    id BIGSERIAL PRIMARY KEY,
    code VARCHAR(20) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL,
    subject_group VARCHAR(50),
    minimum_passing_grade NUMERIC(5,2) NOT NULL DEFAULT 75.00
);

-- Table: academic_schema.teaching_assignments
CREATE TABLE IF NOT EXISTS academic_schema.teaching_assignments (
    id BIGSERIAL PRIMARY KEY,
    academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
    class_room_id BIGINT NOT NULL REFERENCES academic_schema.class_rooms(id) ON DELETE CASCADE,
    subject_id BIGINT NOT NULL REFERENCES academic_schema.subjects(id),
    teacher_id BIGINT NOT NULL REFERENCES academic_schema.teachers(id),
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
    enrolled_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (student_id, academic_year_id)
);

-- Table: academic_schema.grade_components
CREATE TABLE IF NOT EXISTS academic_schema.grade_components (
    id BIGSERIAL PRIMARY KEY,
    academic_term_id BIGINT NOT NULL REFERENCES academic_schema.academic_terms(id) ON DELETE CASCADE,
    teaching_assignment_id BIGINT NOT NULL REFERENCES academic_schema.teaching_assignments(id) ON DELETE CASCADE,
    name VARCHAR(80) NOT NULL,
    weight_percentage NUMERIC(5,2) NOT NULL CHECK (weight_percentage > 0 AND weight_percentage <= 100),
    max_score NUMERIC(5,2) NOT NULL DEFAULT 100.00
);

-- Table: academic_schema.student_grades
CREATE TABLE IF NOT EXISTS academic_schema.student_grades (
    id BIGSERIAL PRIMARY KEY,
    grade_component_id BIGINT NOT NULL REFERENCES academic_schema.grade_components(id) ON DELETE CASCADE,
    student_enrollment_id BIGINT NOT NULL REFERENCES academic_schema.student_class_enrollments(id) ON DELETE CASCADE,
    score NUMERIC(5,2) NOT NULL CHECK (score >= 0),
    teacher_notes TEXT,
    graded_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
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
    UNIQUE (academic_term_id, student_enrollment_id)
);

-- Indexes for academic_schema
CREATE INDEX IF NOT EXISTS idx_academic_enrollments_year_class ON academic_schema.student_class_enrollments(academic_year_id, class_room_id);
CREATE INDEX IF NOT EXISTS idx_academic_subject_summaries_enrollment ON academic_schema.subject_term_summaries(student_enrollment_id, academic_term_id);
CREATE INDEX IF NOT EXISTS idx_academic_admissions_year_status ON academic_schema.admissions(academic_year_id, status);
CREATE INDEX IF NOT EXISTS idx_academic_students_sibling ON academic_schema.students(sibling_group_id) WHERE sibling_group_id IS NOT NULL;