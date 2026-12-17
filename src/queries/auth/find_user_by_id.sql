SELECT id, username, email, password_hash, full_name, is_active, is_verified,
       failed_login_attempts, locked_until
FROM auth_schema.users
WHERE id = $1 AND deleted_at IS NULL
