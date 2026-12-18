SELECT id, code, name, description
FROM auth_schema.permissions
WHERE id = $1
