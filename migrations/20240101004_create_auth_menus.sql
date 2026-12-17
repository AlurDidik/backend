-- ============================================================================
-- MIGRATION: Create auth_schema.menus and auth_schema.role_menus
-- Note: Unified menu & RBAC seed is in 20240101006_seed_menu_matrix_and_users.sql
-- ============================================================================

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
);

CREATE TABLE IF NOT EXISTS auth_schema.role_menus (
    role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
    menu_id SMALLINT NOT NULL REFERENCES auth_schema.menus(id) ON DELETE CASCADE,
    PRIMARY KEY (role_id, menu_id)
);

CREATE INDEX IF NOT EXISTS idx_auth_role_menus_menu ON auth_schema.role_menus(menu_id);
