SELECT m.id, m.parent_id, m.code, m.label, m.path, m.icon, m.menu_group, m.sort_order, m.is_active
FROM auth_schema.role_menus rm
JOIN auth_schema.menus m ON m.id = rm.menu_id
WHERE rm.role_id = $1
ORDER BY m.sort_order ASC, m.id ASC
