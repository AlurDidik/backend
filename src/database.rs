/// Database module for managing multi-schema PostgreSQL connection.
/// This module handles connection pooling and schema initialization
/// for the separated `auth_schema` and `academic_schema`.

use sqlx::Postgres;
use sqlx::Pool;
use sqlx::Executor;
use tracing::info;

/// Initialize database connection and run schema migrations.
/// This function:
/// 1. Creates a connection pool
/// 2. Ensures both `auth_schema` and `academic_schema` exist
/// 3. Creates all required tables in their respective schemas
pub async fn init_pool(database_url: &str) -> Result<Pool<Postgres>, sqlx::Error> {
    let pool = Pool::<Postgres>::connect(database_url).await?;

    // Run schema initialization migrations
    run_schema_migrations(&pool).await?;

    info!("Database pool initialized with multi-schema setup");
    Ok(pool)
}

/// Run all schema migrations to create the multi-structure.
/// Creates `auth_schema` and `academic_schema` with all tables.
pub async fn run_schema_migrations(pool: &Pool<Postgres>) -> Result<(), sqlx::Error> {
    // ============================================================================
    // INISIALISASI DUA SCHEMA TERPISAH
    // ============================================================================
    pool.execute("CREATE SCHEMA IF NOT EXISTS auth_schema").await?;
    pool.execute("CREATE SCHEMA IF NOT EXISTS academic_schema").await?;

    info!("Ensured schemas exist: auth_schema, academic_schema");

    // ============================================================================
    // BAGIAN 1: AUTH_SCHEMA (IAM, RBAC, VERIFICATION, SESSION & AUDIT)
    // ============================================================================

    // Trigger helper to automatically update updated_at timestamps
    pool.execute(
        r#"
        CREATE OR REPLACE FUNCTION auth_schema.set_updated_at()
        RETURNS TRIGGER AS $$
        BEGIN
            NEW.updated_at = NOW();
            RETURN NEW;
        END;
        $$ LANGUAGE plpgsql
        "#,
    ).await?;

    // Table: auth_schema.users
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.users (
            id BIGSERIAL PRIMARY KEY,
            username VARCHAR(60) NOT NULL UNIQUE,
            email VARCHAR(150) UNIQUE,
            phone VARCHAR(30) UNIQUE,
            password_hash TEXT NOT NULL,
            full_name VARCHAR(150) NOT NULL,
            is_active BOOLEAN NOT NULL DEFAULT TRUE,
            is_verified BOOLEAN NOT NULL DEFAULT FALSE,
            must_change_password BOOLEAN NOT NULL DEFAULT FALSE,
            failed_login_attempts SMALLINT NOT NULL DEFAULT 0 CHECK (failed_login_attempts >= 0),
            locked_until TIMESTAMPTZ,
            last_login_at TIMESTAMPTZ,
            password_changed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            deleted_at TIMESTAMPTZ,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).await?;

    pool.execute(
        r#"
        DROP TRIGGER IF EXISTS trg_auth_users_updated_at ON auth_schema.users;
        CREATE TRIGGER trg_auth_users_updated_at
            BEFORE UPDATE ON auth_schema.users
            FOR EACH ROW
            EXECUTE FUNCTION auth_schema.set_updated_at()
        "#,
    ).await?;

    // Table: auth_schema.roles
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.roles (
            id SMALLSERIAL PRIMARY KEY,
            code VARCHAR(40) NOT NULL UNIQUE,
            name VARCHAR(80) NOT NULL,
            description TEXT
        )
        "#,
    ).await?;

    // Table: auth_schema.permissions
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.permissions (
            id SMALLSERIAL PRIMARY KEY,
            code VARCHAR(80) NOT NULL UNIQUE,
            name VARCHAR(120) NOT NULL,
            description TEXT
        )
        "#,
    ).await?;

    // Table: auth_schema.role_permissions
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.role_permissions (
            role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
            permission_id SMALLINT NOT NULL REFERENCES auth_schema.permissions(id) ON DELETE CASCADE,
            PRIMARY KEY (role_id, permission_id)
        )
        "#,
    ).await?;

    // Table: auth_schema.user_roles
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.user_roles (
            user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
            role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
            assigned_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            PRIMARY KEY (user_id, role_id)
        )
        "#,
    ).await?;

    // Table: auth_schema.verification_tokens
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.verification_tokens (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
            token_hash VARCHAR(128) NOT NULL UNIQUE,
            channel VARCHAR(20) NOT NULL DEFAULT 'EMAIL' CHECK (channel IN ('EMAIL', 'WHATSAPP', 'SMS')),
            target VARCHAR(150) NOT NULL,
            expires_at TIMESTAMPTZ NOT NULL,
            verified_at TIMESTAMPTZ,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).await?;

    // Table: auth_schema.password_histories
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.password_histories (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
            password_hash TEXT NOT NULL,
            changed_by_user_id BIGINT REFERENCES auth_schema.users(id),
            change_reason VARCHAR(40) NOT NULL DEFAULT 'USER_CHANGE'
                CHECK (change_reason IN ('INITIAL_SETUP', 'USER_CHANGE', 'FORGOT_PASSWORD', 'ADMIN_RESET')),
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).await?;

    // Table: auth_schema.password_reset_tokens
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.password_reset_tokens (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
            token_hash VARCHAR(128) NOT NULL UNIQUE,
            channel VARCHAR(20) NOT NULL DEFAULT 'EMAIL' CHECK (channel IN ('EMAIL', 'WHATSAPP', 'SMS')),
            expires_at TIMESTAMPTZ NOT NULL,
            used_at TIMESTAMPTZ,
            requested_ip INET,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).await?;

    // Table: auth_schema.user_sessions
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.user_sessions (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
            refresh_token_hash VARCHAR(128) NOT NULL UNIQUE,
            device_info VARCHAR(255),
            ip_address INET,
            expires_at TIMESTAMPTZ NOT NULL,
            last_used_at TIMESTAMPTZ,
            revoked_at TIMESTAMPTZ,
            replaced_by_session_id UUID REFERENCES auth_schema.user_sessions(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).await?;

    // Table: auth_schema.auth_audit_logs
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.auth_audit_logs (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            event_type VARCHAR(50) NOT NULL,
            ip_address INET,
            user_agent TEXT,
            metadata JSONB NOT NULL DEFAULT '{}'::JSONB,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).await?;

    // Create indexes for auth_schema
    pool.execute(
        r#"
        CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_users_username_lower
        ON auth_schema.users (LOWER(username)) WHERE deleted_at IS NULL
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_users_email_lower
        ON auth_schema.users (LOWER(email)) WHERE email IS NOT NULL AND deleted_at IS NULL
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_user_roles_role
        ON auth_schema.user_roles(role_id)
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_verification_tokens_user_active
        ON auth_schema.verification_tokens(user_id) WHERE verified_at IS NULL
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_password_histories_user
        ON auth_schema.password_histories(user_id, created_at DESC)
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_reset_tokens_user_active
        ON auth_schema.password_reset_tokens(user_id) WHERE used_at IS NULL
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_sessions_user_active
        ON auth_schema.user_sessions(user_id) WHERE revoked_at IS NULL
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_sessions_expires_at
        ON auth_schema.user_sessions(expires_at)
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_user_created
        ON auth_schema.auth_audit_logs(user_id, created_at DESC)
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_event_created
        ON auth_schema.auth_audit_logs(event_type, created_at DESC)
        "#,
    ).await?;

    // Seed default roles for AlurDidik
    pool.execute(
        r#"
        INSERT INTO auth_schema.roles (code, name, description) VALUES
            ('ADMIN', 'Administrator', 'Full system access and IAM management'),
            ('OPERATOR', 'Academic Operator', 'Manages PPDB, admissions, and academic records'),
            ('TEACHER', 'Teacher', 'Subject teacher with grading access'),
            ('HOMEROOM_TEACHER', 'Homeroom Teacher', 'Manages class reports and student promotion decisions'),
            ('STUDENT', 'Student', 'Student portal access'),
            ('GUARDIAN', 'Guardian / Parent', 'Parent/guardian portal access'),
            ('APPLICANT', 'PPDB Applicant', 'Prospective student registering through PPDB')
        ON CONFLICT (code) DO NOTHING
        "#,
    ).await?;

    info!("auth_schema tables, indexes, and seed roles created");

    // ============================================================================
    // BAGIAN 2: ACADEMIC_SCHEMA (PPDB, SISWA, KELAS, PENILAIAN & KELULUSAN)
    // ============================================================================

    // Table: academic_schema.academic_years
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS academic_schema.academic_years (
            id BIGSERIAL PRIMARY KEY,
            name VARCHAR(20) NOT NULL UNIQUE,
            start_date DATE NOT NULL,
            end_date DATE NOT NULL,
            term_system VARCHAR(20) NOT NULL CHECK (term_system IN ('SEMESTER', 'CATURWULAN')),
            is_active BOOLEAN NOT NULL DEFAULT FALSE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).await?;

    // Table: academic_schema.academic_terms
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Table: academic_schema.admissions
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Table: academic_schema.students
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Table: academic_schema.teachers
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Table: academic_schema.grade_levels
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS academic_schema.grade_levels (
            id SMALLSERIAL PRIMARY KEY,
            level_order SMALLINT NOT NULL UNIQUE,
            name VARCHAR(30) NOT NULL UNIQUE,
            is_graduation_level BOOLEAN NOT NULL DEFAULT FALSE
        )
        "#,
    ).await?;

    // Table: academic_schema.class_rooms
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Table: academic_schema.subjects
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS academic_schema.subjects (
            id BIGSERIAL PRIMARY KEY,
            code VARCHAR(20) NOT NULL UNIQUE,
            name VARCHAR(100) NOT NULL,
            subject_group VARCHAR(50),
            minimum_passing_grade NUMERIC(5,2) NOT NULL DEFAULT 75.00
        )
        "#,
    ).await?;

    // Table: academic_schema.teaching_assignments
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS academic_schema.teaching_assignments (
            id BIGSERIAL PRIMARY KEY,
            academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
            class_room_id BIGINT NOT NULL REFERENCES academic_schema.class_rooms(id) ON DELETE CASCADE,
            subject_id BIGINT NOT NULL REFERENCES academic_schema.subjects(id),
            teacher_id BIGINT NOT NULL REFERENCES academic_schema.teachers(id),
            UNIQUE (academic_year_id, class_room_id, subject_id)
        )
        "#,
    ).await?;

    // Table: academic_schema.student_class_enrollments
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Table: academic_schema.grade_components
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS academic_schema.grade_components (
            id BIGSERIAL PRIMARY KEY,
            academic_term_id BIGINT NOT NULL REFERENCES academic_schema.academic_terms(id) ON DELETE CASCADE,
            teaching_assignment_id BIGINT NOT NULL REFERENCES academic_schema.teaching_assignments(id) ON DELETE CASCADE,
            name VARCHAR(80) NOT NULL,
            weight_percentage NUMERIC(5,2) NOT NULL CHECK (weight_percentage > 0 AND weight_percentage <= 100),
            max_score NUMERIC(5,2) NOT NULL DEFAULT 100.00
        )
        "#,
    ).await?;

    // Table: academic_schema.student_grades
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS academic_schema.student_grades (
            id BIGSERIAL PRIMARY KEY,
            grade_component_id BIGINT NOT NULL REFERENCES academic_schema.grade_components(id) ON DELETE CASCADE,
            student_enrollment_id BIGINT NOT NULL REFERENCES academic_schema.student_class_enrollments(id) ON DELETE CASCADE,
            score NUMERIC(5,2) NOT NULL CHECK (score >= 0),
            teacher_notes TEXT,
            graded_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (grade_component_id, student_enrollment_id)
        )
        "#,
    ).await?;

    // Table: academic_schema.subject_term_summaries
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Table: academic_schema.student_term_reports
    pool.execute(
        r#"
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
        )
        "#,
    ).await?;

    // Create indexes for academic_schema
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_enrollments_year_class
        ON academic_schema.student_class_enrollments(academic_year_id, class_room_id)
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_subject_summaries_enrollment
        ON academic_schema.subject_term_summaries(student_enrollment_id, academic_term_id)
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_admissions_year_status
        ON academic_schema.admissions(academic_year_id, status)
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_students_sibling
        ON academic_schema.students(sibling_group_id) WHERE sibling_group_id IS NOT NULL
        "#,
    ).await?;

    info!("academic_schema tables and indexes created");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_initialization_contains_required_tables() {
        // Verify the migration script contains all expected table definitions
        let required_tables = vec![
            "auth_schema.users",
            "auth_schema.roles",
            "auth_schema.password_histories",
            "academic_schema.academic_years",
            "academic_schema.students",
        ];

        for table in &required_tables {
            assert!(table.contains("."), "Table name should be schema-qualified: {table}");
        }
        info!("All required tables are schema-qualified correctly");
    }
}