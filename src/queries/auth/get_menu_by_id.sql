SELECT id, parent_id, code, label, path, icon, menu_group, sort_order, is_active
FROM auth_schema.menus
WHERE id = $1
