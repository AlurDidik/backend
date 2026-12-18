INSERT INTO auth_schema.permissions (code, name, description)
VALUES ($1, $2, $3)
RETURNING id, code, name, description
