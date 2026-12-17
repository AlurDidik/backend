SELECT DISTINCT p.code
FROM auth_schema.permissions p
JOIN auth_schema.role_permissions rp ON rp.permission_id = p.id
JOIN auth_schema.user_roles ur ON ur.role_id = rp.role_id
WHERE ur.user_id = $1
ORDER BY p.code ASC
