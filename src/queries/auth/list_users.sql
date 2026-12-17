SELECT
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
FROM auth_schema.users
WHERE deleted_at IS NULL
  AND ($1::text IS NULL OR username ILIKE $1 OR full_name ILIKE $1 OR email ILIKE $1)
  AND ($2::boolean IS NULL OR is_active = $2)
ORDER BY id DESC
LIMIT $3 OFFSET $4
