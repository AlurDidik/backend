-- ============================================================================
-- MIGRATION: Create auth_schema tables
-- ============================================================================
-- Menyediakan identitas, autentikasi, RBAC, verifikasi, sesi, dan audit log IAM

-- Create schema if not exists
CREATE SCHEMA IF NOT EXISTS auth_schema;

-- Trigger helper to automatically update updated_at timestamps
CREATE OR REPLACE FUNCTION auth_schema.set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Table: auth_schema.users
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
);

DROP TRIGGER IF EXISTS trg_auth_users_updated_at ON auth_schema.users;
CREATE TRIGGER trg_auth_users_updated_at
    BEFORE UPDATE ON auth_schema.users
    FOR EACH ROW
    EXECUTE FUNCTION auth_schema.set_updated_at();

-- Table: auth_schema.roles
CREATE TABLE IF NOT EXISTS auth_schema.roles (
    id SMALLSERIAL PRIMARY KEY,
    code VARCHAR(40) NOT NULL UNIQUE,
    name VARCHAR(80) NOT NULL,
    description TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

DROP TRIGGER IF EXISTS trg_auth_roles_updated_at ON auth_schema.roles;
CREATE TRIGGER trg_auth_roles_updated_at
    BEFORE UPDATE ON auth_schema.roles
    FOR EACH ROW
    EXECUTE FUNCTION auth_schema.set_updated_at();

-- Table: auth_schema.permissions
CREATE TABLE IF NOT EXISTS auth_schema.permissions (
    id SMALLSERIAL PRIMARY KEY,
    code VARCHAR(80) NOT NULL UNIQUE,
    name VARCHAR(120) NOT NULL,
    description TEXT,
    created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

DROP TRIGGER IF EXISTS trg_auth_permissions_updated_at ON auth_schema.permissions;
CREATE TRIGGER trg_auth_permissions_updated_at
    BEFORE UPDATE ON auth_schema.permissions
    FOR EACH ROW
    EXECUTE FUNCTION auth_schema.set_updated_at();

-- Table: auth_schema.role_permissions
CREATE TABLE IF NOT EXISTS auth_schema.role_permissions (
    role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
    permission_id SMALLINT NOT NULL REFERENCES auth_schema.permissions(id) ON DELETE CASCADE,
    PRIMARY KEY (role_id, permission_id)
);

-- Table: auth_schema.user_roles
CREATE TABLE IF NOT EXISTS auth_schema.user_roles (
    user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
    role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
    assigned_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, role_id)
);

-- Table: auth_schema.verification_tokens (Account verification via Email/WhatsApp/SMS)
CREATE TABLE IF NOT EXISTS auth_schema.verification_tokens (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
    token_hash VARCHAR(128) NOT NULL UNIQUE,
    channel VARCHAR(20) NOT NULL DEFAULT 'EMAIL' CHECK (channel IN ('EMAIL', 'WHATSAPP', 'SMS')),
    target VARCHAR(150) NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    verified_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: auth_schema.password_histories
CREATE TABLE IF NOT EXISTS auth_schema.password_histories (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
    password_hash TEXT NOT NULL,
    changed_by_user_id BIGINT REFERENCES auth_schema.users(id),
    change_reason VARCHAR(40) NOT NULL DEFAULT 'USER_CHANGE'
        CHECK (change_reason IN ('INITIAL_SETUP', 'USER_CHANGE', 'FORGOT_PASSWORD', 'ADMIN_RESET')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: auth_schema.password_reset_tokens
CREATE TABLE IF NOT EXISTS auth_schema.password_reset_tokens (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
    token_hash VARCHAR(128) NOT NULL UNIQUE,
    channel VARCHAR(20) NOT NULL DEFAULT 'EMAIL' CHECK (channel IN ('EMAIL', 'WHATSAPP', 'SMS')),
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    requested_ip INET,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: auth_schema.user_sessions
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
);

-- Table: auth_schema.auth_audit_logs
CREATE TABLE IF NOT EXISTS auth_schema.auth_audit_logs (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL,
    event_type VARCHAR(50) NOT NULL,
    ip_address INET,
    user_agent TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);


-- Audit actor columns (created_by/updated_by) for existing deployments
ALTER TABLE auth_schema.users ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE auth_schema.users ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE auth_schema.roles ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS created_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS updated_by BIGINT REFERENCES auth_schema.users(id) ON DELETE SET NULL;
ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE auth_schema.permissions ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
-- Indexes for auth_schema
CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_users_username_lower
    ON auth_schema.users (LOWER(username)) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_users_email_lower
    ON auth_schema.users (LOWER(email)) WHERE email IS NOT NULL AND deleted_at IS NULL;

-- FK/support indexes
CREATE INDEX IF NOT EXISTS idx_auth_users_created_by
    ON auth_schema.users(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_auth_users_updated_by
    ON auth_schema.users(updated_by) WHERE updated_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_auth_roles_created_by
    ON auth_schema.roles(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_auth_roles_updated_by
    ON auth_schema.roles(updated_by) WHERE updated_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_auth_permissions_created_by
    ON auth_schema.permissions(created_by) WHERE created_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_auth_permissions_updated_by
    ON auth_schema.permissions(updated_by) WHERE updated_by IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_auth_user_roles_role
    ON auth_schema.user_roles(role_id);
CREATE INDEX IF NOT EXISTS idx_auth_user_roles_assigned_by
    ON auth_schema.user_roles(assigned_by) WHERE assigned_by IS NOT NULL;

-- Token/session lookup & cleanup indexes
CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_verification_tokens_hash
    ON auth_schema.verification_tokens(token_hash);
CREATE INDEX IF NOT EXISTS idx_auth_verification_tokens_user_active
    ON auth_schema.verification_tokens(user_id, expires_at) WHERE verified_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_auth_verification_tokens_expires_at
    ON auth_schema.verification_tokens(expires_at);

CREATE INDEX IF NOT EXISTS idx_auth_password_histories_user
    ON auth_schema.password_histories(user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_auth_password_histories_changed_by
    ON auth_schema.password_histories(changed_by_user_id) WHERE changed_by_user_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_reset_tokens_hash
    ON auth_schema.password_reset_tokens(token_hash);
CREATE INDEX IF NOT EXISTS idx_auth_reset_tokens_user_active
    ON auth_schema.password_reset_tokens(user_id, expires_at) WHERE used_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_auth_reset_tokens_expires_at
    ON auth_schema.password_reset_tokens(expires_at);

CREATE UNIQUE INDEX IF NOT EXISTS idx_auth_sessions_refresh_token_hash
    ON auth_schema.user_sessions(refresh_token_hash);
CREATE INDEX IF NOT EXISTS idx_auth_sessions_user_active
    ON auth_schema.user_sessions(user_id, expires_at) WHERE revoked_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_auth_sessions_expires_at
    ON auth_schema.user_sessions(expires_at);
CREATE INDEX IF NOT EXISTS idx_auth_sessions_replaced_by
    ON auth_schema.user_sessions(replaced_by_session_id) WHERE replaced_by_session_id IS NOT NULL;

-- Audit/query + retention indexes
CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_user_created
    ON auth_schema.auth_audit_logs(user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_event_created
    ON auth_schema.auth_audit_logs(event_type, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_auth_audit_logs_created_at
    ON auth_schema.auth_audit_logs(created_at DESC);

-- Seed default roles for AlurDidik
INSERT INTO auth_schema.roles (code, name, description) VALUES
    ('ADMIN', 'Administrator', 'Full system access and IAM management'),
    ('OPERATOR', 'Academic Operator', 'Manages PPDB, admissions, and academic records'),
    ('TEACHER', 'Teacher', 'Subject teacher with grading access'),
    ('HOMEROOM_TEACHER', 'Homeroom Teacher', 'Manages class reports and student promotion decisions'),
    ('STUDENT', 'Student', 'Student portal access'),
    ('GUARDIAN', 'Guardian / Parent', 'Parent/guardian portal access'),
    ('APPLICANT', 'PPDB Applicant', 'Prospective student registering through PPDB')
ON CONFLICT (code) DO NOTHING;
