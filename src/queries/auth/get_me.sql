SELECT id, username, full_name, email, phone, is_active, is_verified, must_change_password
FROM auth_schema.users
WHERE id = $1 AND deleted_at IS NULL
