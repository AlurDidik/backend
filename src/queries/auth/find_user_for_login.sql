SELECT id, username, email, password_hash, full_name, is_active, is_verified,
       failed_login_attempts, locked_until
FROM auth_schema.users
WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
  AND deleted_at IS NULL
