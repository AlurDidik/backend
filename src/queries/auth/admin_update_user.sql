UPDATE auth_schema.users
SET
    full_name = COALESCE($2, full_name),
    email = COALESCE($3, email),
    phone = COALESCE($4, phone),
    is_active = COALESCE($5, is_active),
    is_verified = COALESCE($6, is_verified),
    must_change_password = COALESCE($7, must_change_password),
    failed_login_attempts = CASE WHEN COALESCE($8, FALSE) THEN 0 ELSE failed_login_attempts END,
    locked_until = CASE WHEN COALESCE($8, FALSE) THEN NULL ELSE locked_until END,
    updated_by = $9,
    updated_at = NOW()
WHERE id = $1 AND deleted_at IS NULL
RETURNING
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
