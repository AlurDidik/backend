SELECT r.code
FROM auth_schema.roles r
JOIN auth_schema.user_roles ur ON ur.role_id = r.id
WHERE ur.user_id = $1
ORDER BY r.id ASC
