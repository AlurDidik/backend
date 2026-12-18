SELECT p.code
FROM auth_schema.role_permissions rp
JOIN auth_schema.permissions p ON p.id = rp.permission_id
WHERE rp.role_id = $1
ORDER BY p.code ASC
