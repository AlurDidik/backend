INSERT INTO auth_schema.menus (code, label, path, parent_id, icon, menu_group, sort_order, is_active)
VALUES ($1, $2, $3, $4, COALESCE($5, 'circle'), COALESCE($6, 'Umum'), COALESCE($7, 0), COALESCE($8, TRUE))
ON CONFLICT (code) DO UPDATE SET
    label = EXCLUDED.label,
    path = EXCLUDED.path,
    parent_id = EXCLUDED.parent_id,
    icon = EXCLUDED.icon,
    menu_group = EXCLUDED.menu_group,
    sort_order = EXCLUDED.sort_order,
    is_active = EXCLUDED.is_active,
    updated_at = NOW()
RETURNING id, parent_id, code, label, path, icon, menu_group, sort_order, is_active
