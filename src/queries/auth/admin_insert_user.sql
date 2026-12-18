INSERT INTO auth_schema.users (
    username,
    email,
    phone,
    password_hash,
    full_name,
    is_active,
    is_verified,
    must_change_password,
    created_by,
    updated_by
)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $9)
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
