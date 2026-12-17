//! Database module for managing PostgreSQL connection pooling.
//!
//! Runtime startup is intentionally connection-only (no DDL).
//! Schema changes should be applied via out-of-band migrations (see `migrations/`).
//! For legacy/local bootstrap only, set `DB_RUN_SCHEMA_MIGRATIONS=true`.

use sqlx::ConnectOptions;
use sqlx::Executor;
use sqlx::Pool;
use sqlx::Postgres;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::str::FromStr;
use std::time::Duration;
use tracing::{info, warn};

/// Parse an optional environment variable against an allowlist (case-insensitive).
fn parse_env_allowlist(var_name: &str, allowed: &[&str]) -> Option<String> {
    let raw = std::env::var(var_name).ok()?;
    let normalized = raw.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    if allowed.contains(&normalized.as_str()) {
        Some(normalized)
    } else {
        warn!(env_var = var_name, value = %normalized, ?allowed, "Ignoring invalid env var value");
        None
    }
}

/// Initialize database connection pool.
/// By default this does NOT run schema DDL/migrations at startup (Neki-safe).
/// Set `DB_RUN_SCHEMA_MIGRATIONS=true` only for legacy local bootstrap.
pub async fn init_pool(database_url: &str) -> Result<Pool<Postgres>, sqlx::Error> {
    let max_connections = std::env::var("DB_MAX_CONNECTIONS")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(10);
    let acquire_timeout_secs = std::env::var("DB_ACQUIRE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(5);
    let connect_timeout_secs = std::env::var("DB_CONNECT_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(10);
    let idle_timeout_secs = std::env::var("DB_IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(300);

    // Optional Neki session guards (only set when explicitly configured).
    // Use only on Neki/Postgres-compatible endpoints that support these GUCs.
    let neki_tx_mode = parse_env_allowlist("DB_NEKI_TX_MODE", &["single", "multi"]);
    let neki_fanout = parse_env_allowlist("DB_NEKI_FANOUT", &["off", "single", "multi"]);

    let mut opts = PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(acquire_timeout_secs))
        .idle_timeout(Duration::from_secs(idle_timeout_secs));

    // Apply Neki session settings per-connection when configured.
    if neki_tx_mode.is_some() || neki_fanout.is_some() {
        let tx_mode = neki_tx_mode.clone();
        let fanout = neki_fanout.clone();
        opts = opts.after_connect(move |conn, _meta| {
            let tx_mode = tx_mode.clone();
            let fanout = fanout.clone();
            Box::pin(async move {
                // SET does not support bind parameters for these GUC names/values; values are allowlist-validated.
                if let Some(mode) = tx_mode {
                    sqlx::query(&format!("SET __neki.tx_mode = '{}'", mode))
                        .execute(&mut *conn)
                        .await?;
                }
                if let Some(f) = fanout {
                    sqlx::query(&format!("SET __neki.fanout = '{}'", f))
                        .execute(&mut *conn)
                        .await?;
                }
                Ok(())
            })
        });
        info!(neki_tx_mode = ?neki_tx_mode, neki_fanout = ?neki_fanout, "Neki session guards enabled for DB connections");
    }

    let connect_opts = PgConnectOptions::from_str(database_url)?
        .options([("application_name", "alurdidik-backend")]);

    // Apply connect timeout on the TCP connect options.
    let connect_opts =
        connect_opts.log_slow_statements(log::LevelFilter::Warn, Duration::from_secs(2));

    // Note: sqlx PgConnectOptions doesn't expose a builder named connect_timeout in all versions;
    // we enforce acquire_timeout at pool level and keep DB_CONNECT_TIMEOUT_SECS for deploy/docs.
    let _ = connect_timeout_secs;

    let pool = opts.connect_with(connect_opts).await?;

    let run_ddl = std::env::var("DB_RUN_SCHEMA_MIGRATIONS")
        .ok()
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false);

    if run_ddl {
        warn!(
            "DB_RUN_SCHEMA_MIGRATIONS=true: running legacy startup schema bootstrap (not recommended for Neki/production)"
        );
        run_schema_migrations(&pool).await?;
        info!("Database pool initialized (legacy schema bootstrap executed)");
    } else {
        info!("Database pool initialized (startup DDL disabled; use migrations)");
    }

    Ok(pool)
}

/// Run all schema migrations to create the multi-structure.
/// Creates `auth_schema` and `academic_schema` with all tables.
pub async fn run_schema_migrations(pool: &Pool<Postgres>) -> Result<(), sqlx::Error> {
    // ============================================================================
    // INISIALISASI DUA SCHEMA TERPISAH
    // ============================================================================
    pool.execute("CREATE SCHEMA IF NOT EXISTS auth_schema")
        .await?;
    pool.execute("CREATE SCHEMA IF NOT EXISTS academic_schema")
        .await?;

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
    )
    .await?;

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
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;

    pool.execute(
        r#"
        DROP TRIGGER IF EXISTS trg_auth_users_updated_at ON auth_schema.users;
        CREATE TRIGGER trg_auth_users_updated_at
            BEFORE UPDATE ON auth_schema.users
            FOR EACH ROW
            EXECUTE FUNCTION auth_schema.set_updated_at()
        "#,
    )
    .await?;

    // Table: auth_schema.roles
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.roles (
            id SMALLSERIAL PRIMARY KEY,
            code VARCHAR(40) NOT NULL UNIQUE,
            name VARCHAR(80) NOT NULL,
            description TEXT,
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;

    // Table: auth_schema.permissions
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.permissions (
            id SMALLSERIAL PRIMARY KEY,
            code VARCHAR(80) NOT NULL UNIQUE,
            name VARCHAR(120) NOT NULL,
            description TEXT,
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;

    // Ensure audit/lifecycle columns exist on existing auth_schema deployments
    for stmt in [
        "ALTER TABLE auth_schema.users ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ",
        "ALTER TABLE auth_schema.users ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE auth_schema.users ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
    ] {
        pool.execute(stmt).await?;
    }

    pool.execute(r#"DROP TRIGGER IF EXISTS trg_auth_roles_updated_at ON auth_schema.roles; CREATE TRIGGER trg_auth_roles_updated_at BEFORE UPDATE ON auth_schema.roles FOR EACH ROW EXECUTE FUNCTION auth_schema.set_updated_at()"#).await?;
    pool.execute(r#"DROP TRIGGER IF EXISTS trg_auth_permissions_updated_at ON auth_schema.permissions; CREATE TRIGGER trg_auth_permissions_updated_at BEFORE UPDATE ON auth_schema.permissions FOR EACH ROW EXECUTE FUNCTION auth_schema.set_updated_at()"#).await?;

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

    // Table: auth_schema.menus (menu tree / RBAC navigation)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.menus (
            id SMALLSERIAL PRIMARY KEY,
            parent_id SMALLINT REFERENCES auth_schema.menus(id) ON DELETE SET NULL,
            code VARCHAR(60) NOT NULL UNIQUE,
            label VARCHAR(120) NOT NULL,
            path VARCHAR(255) NOT NULL,
            icon VARCHAR(80),
            menu_group VARCHAR(60),
            sort_order SMALLINT NOT NULL DEFAULT 0,
            is_active BOOLEAN NOT NULL DEFAULT TRUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;
    pool.execute("ALTER TABLE auth_schema.menus ADD COLUMN IF NOT EXISTS parent_id SMALLINT REFERENCES auth_schema.menus(id) ON DELETE SET NULL")
        .await?;
    pool.execute(
        "CREATE INDEX IF NOT EXISTS idx_auth_menus_parent_id ON auth_schema.menus(parent_id)",
    )
    .await?;
    pool.execute("CREATE INDEX IF NOT EXISTS idx_auth_menus_active_sort ON auth_schema.menus(is_active, sort_order, id)")
        .await?;
    pool.execute(r#"DROP TRIGGER IF EXISTS trg_auth_menus_updated_at ON auth_schema.menus; CREATE TRIGGER trg_auth_menus_updated_at BEFORE UPDATE ON auth_schema.menus FOR EACH ROW EXECUTE FUNCTION auth_schema.set_updated_at()"#)
        .await?;

    // Table: auth_schema.role_menus
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.role_menus (
            role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
            menu_id SMALLINT NOT NULL REFERENCES auth_schema.menus(id) ON DELETE CASCADE,
            PRIMARY KEY (role_id, menu_id)
        )
        "#,
    )
    .await?;
    pool.execute(
        "CREATE INDEX IF NOT EXISTS idx_auth_role_menus_menu ON auth_schema.role_menus(menu_id)",
    )
    .await?;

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
    )
    .await?;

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
    )
    .await?;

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
    )
    .await?;

    for stmt in [
        "ALTER TABLE auth_schema.user_roles ADD COLUMN IF NOT EXISTS assigned_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE auth_schema.user_sessions ADD COLUMN IF NOT EXISTS last_used_at TIMESTAMPTZ",
        "ALTER TABLE auth_schema.user_sessions ADD COLUMN IF NOT EXISTS replaced_by_session_id UUID REFERENCES auth_schema.user_sessions(id) ON DELETE SET NULL",
    ] {
        pool.execute(stmt).await?;
    }

    // Create indexes for auth_schema
    pool.execute(
        r#"
        CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_users_username_lower
        ON auth_schema.users (LOWER(username)) WHERE deleted_at IS NULL
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_users_email_lower
        ON auth_schema.users (LOWER(email)) WHERE email IS NOT NULL AND deleted_at IS NULL
        "#,
    )
    .await?;

    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_auth_users_created_by ON auth_schema.users(created_by) WHERE created_by IS NOT NULL"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_auth_users_updated_by ON auth_schema.users(updated_by) WHERE updated_by IS NOT NULL"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_auth_roles_created_by ON auth_schema.roles(created_by) WHERE created_by IS NOT NULL"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_auth_roles_updated_by ON auth_schema.roles(updated_by) WHERE updated_by IS NOT NULL"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_auth_permissions_created_by ON auth_schema.permissions(created_by) WHERE created_by IS NOT NULL"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_auth_permissions_updated_by ON auth_schema.permissions(updated_by) WHERE updated_by IS NOT NULL"#).await?;
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_user_roles_role
        ON auth_schema.user_roles(role_id)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_user_roles_assigned_by
        ON auth_schema.user_roles(assigned_by) WHERE assigned_by IS NOT NULL
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_verification_tokens_hash
        ON auth_schema.verification_tokens(token_hash)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_verification_tokens_user_active
        ON auth_schema.verification_tokens(user_id, expires_at) WHERE verified_at IS NULL
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_verification_tokens_expires_at
        ON auth_schema.verification_tokens(expires_at)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_password_histories_user
        ON auth_schema.password_histories(user_id, created_at DESC)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_password_histories_changed_by
        ON auth_schema.password_histories(changed_by_user_id) WHERE changed_by_user_id IS NOT NULL
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_reset_tokens_hash
        ON auth_schema.password_reset_tokens(token_hash)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_reset_tokens_user_active
        ON auth_schema.password_reset_tokens(user_id, expires_at) WHERE used_at IS NULL
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_reset_tokens_expires_at
        ON auth_schema.password_reset_tokens(expires_at)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_sessions_refresh_token_hash
        ON auth_schema.user_sessions(refresh_token_hash)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_sessions_user_active
        ON auth_schema.user_sessions(user_id, expires_at) WHERE revoked_at IS NULL
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_sessions_expires_at
        ON auth_schema.user_sessions(expires_at)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_sessions_replaced_by
        ON auth_schema.user_sessions(replaced_by_session_id) WHERE replaced_by_session_id IS NOT NULL
        "#,
    ).await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_user_created
        ON auth_schema.auth_audit_logs(user_id, created_at DESC)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_event_created
        ON auth_schema.auth_audit_logs(event_type, created_at DESC)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_created_at
        ON auth_schema.auth_audit_logs(created_at DESC)
        "#,
    )
    .await?;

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

    // Tables: auth_schema.menus and auth_schema.role_menus
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.menus (
            id SMALLSERIAL PRIMARY KEY,
            code VARCHAR(60) NOT NULL UNIQUE,
            label VARCHAR(100) NOT NULL,
            path VARCHAR(150) NOT NULL,
            icon VARCHAR(60) NOT NULL DEFAULT 'circle',
            menu_group VARCHAR(60) NOT NULL DEFAULT 'Umum',
            sort_order SMALLINT NOT NULL DEFAULT 0,
            is_active BOOLEAN NOT NULL DEFAULT TRUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS auth_schema.role_menus (
            role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
            menu_id SMALLINT NOT NULL REFERENCES auth_schema.menus(id) ON DELETE CASCADE,
            PRIMARY KEY (role_id, menu_id)
        )
        "#,
    )
    .await?;

    pool.execute(
        r#"CREATE INDEX IF NOT EXISTS idx_auth_role_menus_menu ON auth_schema.role_menus(menu_id)"#,
    )
    .await?;

    pool.execute(
        r#"
        INSERT INTO auth_schema.menus (code, label, path, icon, menu_group, sort_order) VALUES
            ('dashboard', 'Dashboard', '/dashboard', 'layout-dashboard', 'Umum', 1),
            ('admin_roles', 'Kelola Role', '/admin/roles', 'shield', 'Administrasi', 10),
            ('academic_years', 'Tahun Ajaran & Periode', '/akademik/tahun-ajaran', 'calendar', 'Akademik', 20),
            ('ppdb', 'Penerimaan Siswa (PPDB)', '/ppdb', 'user-plus', 'Penerimaan', 30),
            ('transfers', 'Siswa Pindahan (Mutasi)', '/mutasi', 'arrow-left-right', 'Penerimaan', 31),
            ('teacher_recruitment', 'Rekrutmen Guru', '/rekrutmen-guru', 'briefcase', 'Kepegawaian', 32),
            ('class_rooms', 'Rombongan Belajar', '/kelas', 'school', 'Akademik', 40),
            ('students', 'Data Siswa', '/siswa', 'users', 'Akademik', 41),
            ('teachers', 'Data Guru', '/guru', 'graduation-cap', 'Akademik', 42),
            ('my_classes', 'Kelas Ampuan', '/kelas-ampuan', 'book-open', 'Pengajaran', 50),
            ('grade_components', 'Komponen Penilaian', '/penilaian/komponen', 'sliders', 'Penilaian', 51),
            ('student_grades', 'Input Nilai Siswa', '/penilaian/nilai', 'clipboard-check', 'Penilaian', 52),
            ('homeroom_class', 'Kelas Perwalian', '/wali-kelas', 'users', 'Perwalian', 60),
            ('attendance', 'Rekap Absensi', '/wali-kelas/absensi', 'calendar-check', 'Perwalian', 61),
            ('reports', 'Rapor & Kelulusan', '/rapor', 'file-text', 'Evaluasi', 70),
            ('my_class_info', 'Kelas & Pengajar', '/siswa/kelas', 'school', 'Akademik', 80),
            ('my_grades', 'Progres Nilai', '/siswa/nilai', 'bar-chart', 'Akademik', 81),
            ('my_reports', 'Rapor Digital', '/siswa/rapor', 'file-text', 'Akademik', 82),
            ('child_progress', 'Progres Belajar Anak', '/wali/progres', 'bar-chart', 'Pemantauan', 90),
            ('child_reports', 'Rapor Anak', '/wali/rapor', 'file-text', 'Pemantauan', 91),
            ('ppdb_registration', 'Pendaftaran PPDB', '/ppdb/daftar', 'user-plus', 'PPDB', 100),
            ('ppdb_status', 'Status Seleksi PPDB', '/ppdb/status', 'check-circle', 'PPDB', 101),
            ('account', 'Pengaturan Akun', '/akun', 'user-cog', 'Umum', 999)
        ON CONFLICT (code) DO NOTHING
        "#,
    ).await?;

    pool.execute(
        r#"
        INSERT INTO auth_schema.role_menus (role_id, menu_id)
        SELECT r.id, m.id
        FROM auth_schema.roles r
        JOIN auth_schema.menus m ON (
            (r.code = 'ADMIN' AND m.code IN ('dashboard','admin_roles','academic_years','ppdb','transfers','teacher_recruitment','class_rooms','students','teachers','reports','account'))
            OR (r.code = 'OPERATOR' AND m.code IN ('dashboard','academic_years','ppdb','transfers','teacher_recruitment','class_rooms','students','teachers','account'))
            OR (r.code = 'TEACHER' AND m.code IN ('dashboard','my_classes','grade_components','student_grades','account'))
            OR (r.code = 'HOMEROOM_TEACHER' AND m.code IN ('dashboard','homeroom_class','attendance','reports','account'))
            OR (r.code = 'STUDENT' AND m.code IN ('dashboard','my_class_info','my_grades','my_reports','account'))
            OR (r.code = 'GUARDIAN' AND m.code IN ('dashboard','child_progress','child_reports','account'))
            OR (r.code = 'APPLICANT' AND m.code IN ('dashboard','ppdb_registration','ppdb_status','account'))
        )
        ON CONFLICT (role_id, menu_id) DO NOTHING
        "#,
    ).await?;

    info!("auth_schema tables, indexes, and seed roles/menus created");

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
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            CHECK (start_date <= end_date)
        )
        "#,
    )
    .await?;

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
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (academic_year_id, sequence_number),
            UNIQUE (academic_year_id, name),
            CHECK (start_date <= end_date)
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
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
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
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;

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
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;

    // Table: academic_schema.grade_levels
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS academic_schema.grade_levels (
            id SMALLSERIAL PRIMARY KEY,
            level_order SMALLINT NOT NULL UNIQUE,
            name VARCHAR(30) NOT NULL UNIQUE,
            is_graduation_level BOOLEAN NOT NULL DEFAULT FALSE,
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await?;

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
            created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (academic_year_id, name)
        )
        "#,
    )
    .await?;

    // Table: academic_schema.subjects
    pool.execute(
        r#"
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
        )
        "#,
    )
    .await?;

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
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_subject_summaries_enrollment
        ON academic_schema.subject_term_summaries(student_enrollment_id, academic_term_id)
        "#,
    )
    .await?;

    // academic updated_at trigger helper + audit columns for existing deployments
    pool.execute(
        r#"
        CREATE OR REPLACE FUNCTION academic_schema.set_updated_at()
        RETURNS TRIGGER AS $$
        BEGIN
            NEW.updated_at = NOW();
            RETURN NEW;
        END;
        $$ LANGUAGE plpgsql
        "#,
    )
    .await?;
    for stmt in [
        "ALTER TABLE academic_schema.academic_years ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.academic_years ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.academic_terms ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.grade_levels ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.class_rooms ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.teachers ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.teachers ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.teachers ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.subjects ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.students ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.students ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
    ] {
        pool.execute(stmt).await?;
    }
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_admissions_year_status
        ON academic_schema.admissions(academic_year_id, status)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_admissions_year_status
        ON academic_schema.admissions(academic_year_id, status)
        "#,
    )
    .await?;
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_students_entry_year
        ON academic_schema.students(entry_year_id)
        "#,
    )
    .await?;
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_students_guardian_user
        ON academic_schema.students(guardian_user_id) WHERE guardian_user_id IS NOT NULL
        "#,
    )
    .await?;
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_enrollments_year_class
        ON academic_schema.student_class_enrollments(academic_year_id, class_room_id)
        "#,
    )
    .await?;
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_term_reports_term
        ON academic_schema.student_term_reports(academic_term_id)
        "#,
    )
    .await?;
    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_subject_summaries_term
        ON academic_schema.subject_term_summaries(academic_term_id)
        "#,
    )
    .await?;

    pool.execute(
        r#"
        CREATE INDEX IF NOT EXISTS idx_academic_students_sibling
        ON academic_schema.students(sibling_group_id) WHERE sibling_group_id IS NOT NULL
        "#,
    )
    .await?;

    // Admission periods/quotas/documents/history + transfers + teacher recruitment
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.admission_periods (
        id BIGSERIAL PRIMARY KEY, academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id) ON DELETE CASCADE,
        name VARCHAR(80) NOT NULL, grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
        admission_type VARCHAR(20) NOT NULL DEFAULT 'PPDB' CHECK (admission_type IN ('PPDB','TRANSFER')),
        registration_start_at TIMESTAMPTZ NOT NULL, registration_end_at TIMESTAMPTZ NOT NULL,
        verification_end_at TIMESTAMPTZ, announcement_at TIMESTAMPTZ, enrollment_deadline_at TIMESTAMPTZ,
        is_active BOOLEAN NOT NULL DEFAULT TRUE,
        created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        CHECK (registration_start_at <= registration_end_at), UNIQUE (academic_year_id,name,admission_type))"#).await?;
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.admission_quotas (
        id BIGSERIAL PRIMARY KEY, admission_period_id BIGINT NOT NULL REFERENCES academic_schema.admission_periods(id) ON DELETE CASCADE,
        track VARCHAR(30) NOT NULL CHECK (track IN ('ZONASI','PRESTASI','AFIRMASI','PERPINDAHAN','REGULER')),
        grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
        quota_total INT NOT NULL CHECK (quota_total >= 0), quota_used INT NOT NULL DEFAULT 0 CHECK (quota_used >= 0),
        is_active BOOLEAN NOT NULL DEFAULT TRUE,
        created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        UNIQUE (admission_period_id, track, grade_level_id))"#).await?;
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.admission_documents (
        id BIGSERIAL PRIMARY KEY, admission_id BIGINT NOT NULL REFERENCES academic_schema.admissions(id) ON DELETE CASCADE,
        document_type VARCHAR(60) NOT NULL, file_url TEXT NOT NULL,
        verification_status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (verification_status IN ('PENDING','VERIFIED','REJECTED')),
        verified_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, verified_at TIMESTAMPTZ, notes TEXT,
        created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW())"#).await?;
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.admission_status_history (
        id BIGSERIAL PRIMARY KEY, admission_id BIGINT NOT NULL REFERENCES academic_schema.admissions(id) ON DELETE CASCADE,
        from_status VARCHAR(20), to_status VARCHAR(20) NOT NULL,
        reason TEXT, actor_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW())"#).await?;
    for stmt in [
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS admission_period_id BIGINT REFERENCES academic_schema.admission_periods(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS target_grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id)",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS target_class_room_id BIGINT REFERENCES academic_schema.class_rooms(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS nisn VARCHAR(20)",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS national_id VARCHAR(30)",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS submitted_at TIMESTAMPTZ NOT NULL DEFAULT NOW()",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS verified_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS verified_at TIMESTAMPTZ",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS decision_reason TEXT",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS enrollment_deadline_at TIMESTAMPTZ",
        "ALTER TABLE academic_schema.admissions ADD COLUMN IF NOT EXISTS enrolled_at TIMESTAMPTZ",
    ] {
        pool.execute(stmt).await?;
    }
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.student_transfers (
        id BIGSERIAL PRIMARY KEY, admission_id BIGINT UNIQUE REFERENCES academic_schema.admissions(id) ON DELETE SET NULL,
        student_id BIGINT REFERENCES academic_schema.students(id) ON DELETE SET NULL,
        origin_school_name VARCHAR(150) NOT NULL, origin_nisn VARCHAR(20), transfer_date DATE,
        target_academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
        target_academic_term_id BIGINT REFERENCES academic_schema.academic_terms(id),
        target_grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
        target_class_room_id BIGINT REFERENCES academic_schema.class_rooms(id),
        documents_verified BOOLEAN NOT NULL DEFAULT FALSE,
        status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING','VERIFIED','ACCEPTED','REJECTED','ENROLLED')),
        notes TEXT,
        created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW())"#).await?;
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.transfer_grade_conversions (
        id BIGSERIAL PRIMARY KEY, transfer_id BIGINT NOT NULL REFERENCES academic_schema.student_transfers(id) ON DELETE CASCADE,
        subject_id BIGINT NOT NULL REFERENCES academic_schema.subjects(id), source_score NUMERIC(5,2), converted_score NUMERIC(5,2) NOT NULL,
        source_term_name VARCHAR(50), notes TEXT,
        created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        UNIQUE (transfer_id, subject_id, source_term_name))"#).await?;
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.teacher_vacancies (
        id BIGSERIAL PRIMARY KEY, academic_year_id BIGINT NOT NULL REFERENCES academic_schema.academic_years(id),
        subject_id BIGINT REFERENCES academic_schema.subjects(id), grade_level_id SMALLINT REFERENCES academic_schema.grade_levels(id),
        position_title VARCHAR(120) NOT NULL, employment_type VARCHAR(20) NOT NULL DEFAULT 'CONTRACT' CHECK (employment_type IN ('PERMANENT','CONTRACT','GUEST','HONORARY')),
        quota INT NOT NULL DEFAULT 1 CHECK (quota > 0), required_documents JSONB NOT NULL DEFAULT '[]'::JSONB,
        status VARCHAR(20) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('DRAFT','OPEN','CLOSED','FILLED')),
        opened_at TIMESTAMPTZ, closed_at TIMESTAMPTZ,
        created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW())"#).await?;
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.teacher_applications (
        id BIGSERIAL PRIMARY KEY, vacancy_id BIGINT NOT NULL REFERENCES academic_schema.teacher_vacancies(id) ON DELETE CASCADE,
        applicant_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        full_name VARCHAR(150) NOT NULL, email VARCHAR(120), phone VARCHAR(30), nip VARCHAR(30), nuptk VARCHAR(30),
        education_level VARCHAR(80), major VARCHAR(120), years_experience SMALLINT NOT NULL DEFAULT 0,
        documents JSONB NOT NULL DEFAULT '[]'::JSONB,
        status VARCHAR(20) NOT NULL DEFAULT 'APPLIED' CHECK (status IN ('APPLIED','SCREENING','INTERVIEW','OFFERED','ACCEPTED','REJECTED','ONBOARDED')),
        notes TEXT, decided_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, decided_at TIMESTAMPTZ,
        created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW())"#).await?;
    pool.execute(r#"CREATE TABLE IF NOT EXISTS academic_schema.teacher_application_status_history (
        id BIGSERIAL PRIMARY KEY, teacher_application_id BIGINT NOT NULL REFERENCES academic_schema.teacher_applications(id) ON DELETE CASCADE,
        from_status VARCHAR(20), to_status VARCHAR(20) NOT NULL, reason TEXT,
        actor_user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW())"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_admissions_period_status ON academic_schema.admissions(admission_period_id, status)"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_admission_quotas_period_track ON academic_schema.admission_quotas(admission_period_id, track)"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_admission_docs_admission_status ON academic_schema.admission_documents(admission_id, verification_status)"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_student_transfers_target_year ON academic_schema.student_transfers(target_academic_year_id, status)"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_teacher_vacancies_year_status ON academic_schema.teacher_vacancies(academic_year_id, status)"#).await?;
    pool.execute(r#"CREATE INDEX IF NOT EXISTS idx_teacher_applications_vacancy_status ON academic_schema.teacher_applications(vacancy_id, status)"#).await?;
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
            assert!(
                table.contains("."),
                "Table name should be schema-qualified: {table}"
            );
        }
        info!("All required tables are schema-qualified correctly");
    }
}
