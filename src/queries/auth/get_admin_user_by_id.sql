SELECT
    id,
    username,
    full_name,
    email,
    phone,
    is_active,
    is_verified,
    must_change_password,
    failed_login_attempts,
    locked_until::text AS locked_until,
    last_login_at::text AS last_login_at,
    created_at::text AS created_at
FROM auth_schema.users
WHERE id = $1 AND deleted_at IS NULL
