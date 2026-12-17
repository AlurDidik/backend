SELECT COUNT(*)
FROM auth_schema.users
WHERE deleted_at IS NULL
  AND ($1::text IS NULL OR username ILIKE $1 OR full_name ILIKE $1 OR email ILIKE $1)
  AND ($2::boolean IS NULL OR is_active = $2)
