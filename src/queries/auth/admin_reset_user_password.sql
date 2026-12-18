UPDATE auth_schema.users
SET
    password_hash = $2,
    must_change_password = $3,
    password_changed_at = NOW(),
    failed_login_attempts = 0,
    locked_until = NULL,
    updated_by = $4,
    updated_at = NOW()
WHERE id = $1 AND deleted_at IS NULL
