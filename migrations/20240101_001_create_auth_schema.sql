-- ============================================================================
-- MIGRATION: Create auth_schema tables
-- ============================================================================
-- Menyediakan identitas, autentikasi, sesi, dan audit log untuk IAM

-- Create schema if not exists
CREATE SCHEMA IF NOT EXISTS auth_schema;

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
    failed_login_attempts SMALLINT NOT NULL DEFAULT 0,
    locked_until TIMESTAMPTZ,
    last_login_at TIMESTAMPTZ,
    password_changed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table: auth_schema.roles
CREATE TABLE IF NOT EXISTS auth_schema.roles (
    id SMALLSERIAL PRIMARY KEY,
    code VARCHAR(40) NOT NULL UNIQUE,
    name VARCHAR(80) NOT NULL,
    description TEXT
);

-- Table: auth_schema.user_roles
CREATE TABLE IF NOT EXISTS auth_schema.user_roles (
    user_id BIGINT NOT NULL REFERENCES auth_schema.users(id) ON DELETE CASCADE,
    role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, role_id)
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
    revoked_at TIMESTAMPTZ,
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

-- Indexes for auth_schema
CREATE INDEX IF NOT EXISTS idx_auth_password_histories_user ON auth_schema.password_histories(user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_auth_reset_tokens_user_active ON auth_schema.password_reset_tokens(user_id) WHERE used_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_auth_sessions_user_active ON auth_schema.user_sessions(user_id) WHERE revoked_at IS NULL;