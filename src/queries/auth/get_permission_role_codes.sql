SELECT r.code
FROM auth_schema.role_permissions rp
JOIN auth_schema.roles r ON r.id = rp.role_id
WHERE rp.permission_id = $1
ORDER BY r.code ASC
