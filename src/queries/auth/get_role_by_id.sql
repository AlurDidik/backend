SELECT id, code, name, description
FROM auth_schema.roles
WHERE id = $1
