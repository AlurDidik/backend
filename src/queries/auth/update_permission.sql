UPDATE auth_schema.permissions
SET
    code = COALESCE($2, code),
    name = COALESCE($3, name),
    description = COALESCE($4, description),
    updated_at = NOW()
WHERE id = $1
RETURNING id, code, name, description
