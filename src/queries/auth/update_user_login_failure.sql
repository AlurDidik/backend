UPDATE auth_schema.users
SET failed_login_attempts = $2, locked_until = $3
WHERE id = $1
