INSERT INTO auth_schema.role_menus (role_id, menu_id)
VALUES ($1, $2)
ON CONFLICT (role_id, menu_id) DO NOTHING
