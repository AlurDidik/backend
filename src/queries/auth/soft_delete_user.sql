UPDATE auth_schema.users
SET deleted_at = NOW(), is_active = FALSE, updated_by = $2
WHERE id = $1 AND deleted_at IS NULL
