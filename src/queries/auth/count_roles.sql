SELECT COUNT(*)
FROM auth_schema.roles
WHERE ($1::text IS NULL OR code ILIKE $1 OR name ILIKE $1 OR COALESCE(description, '') ILIKE $1)
