UPDATE auth_schema.users
SET password_hash = $2, password_changed_at = NOW()
WHERE id = $1
