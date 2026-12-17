UPDATE auth_schema.users
SET
    is_active = COALESCE($2, is_active),
    is_verified = COALESCE($3, is_verified),
    failed_login_attempts = CASE WHEN $4 THEN 0 ELSE failed_login_attempts END,
    locked_until = CASE WHEN $4 THEN NULL ELSE locked_until END,
    updated_by = $5
WHERE id = $1 AND deleted_at IS NULL
RETURNING
    id,
    username,
    full_name,
    email,
    phone,
    is_active,
    is_verified,
    failed_login_attempts,
    locked_until::text AS locked_until,
    last_login_at::text AS last_login_at,
    created_at::text AS created_at
