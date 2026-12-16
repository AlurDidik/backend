-- Add submenu support for auth_schema.menus
ALTER TABLE auth_schema.menus
    ADD COLUMN IF NOT EXISTS parent_id SMALLINT NULL REFERENCES auth_schema.menus(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_auth_menus_parent_id ON auth_schema.menus(parent_id);

-- Ensure code uniqueness remains (already unique) and add helpful index for active tree reads
CREATE INDEX IF NOT EXISTS idx_auth_menus_active_sort ON auth_schema.menus(is_active, sort_order, id);
