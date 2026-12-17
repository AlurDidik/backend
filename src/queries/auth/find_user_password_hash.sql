SELECT password_hash
FROM auth_schema.users
WHERE id = $1 AND deleted_at IS NULL
