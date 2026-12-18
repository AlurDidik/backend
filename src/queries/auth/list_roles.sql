SELECT id, code, name, description
FROM auth_schema.roles
WHERE ($1::text IS NULL OR code ILIKE $1 OR name ILIKE $1 OR COALESCE(description, '') ILIKE $1)
ORDER BY id ASC
LIMIT $2 OFFSET $3
