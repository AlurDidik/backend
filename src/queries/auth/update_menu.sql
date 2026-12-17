UPDATE auth_schema.menus
SET
    label = COALESCE($2, label),
    path = COALESCE($3, path),
    parent_id = CASE WHEN $4 THEN NULL ELSE COALESCE($5, parent_id) END,
    icon = COALESCE($6, icon),
    menu_group = COALESCE($7, menu_group),
    sort_order = COALESCE($8, sort_order),
    is_active = COALESCE($9, is_active),
    updated_at = NOW()
WHERE id = $1
RETURNING id, parent_id, code, label, path, icon, menu_group, sort_order, is_active
