SELECT DISTINCT m.id, m.parent_id, m.code, m.label, m.path, m.icon, m.menu_group, m.sort_order, m.is_active
FROM auth_schema.menus m
JOIN auth_schema.role_menus rm ON rm.menu_id = m.id
JOIN auth_schema.roles r ON r.id = rm.role_id
WHERE m.is_active = TRUE
  AND r.code = ANY($1)
ORDER BY m.sort_order ASC, m.id ASC
