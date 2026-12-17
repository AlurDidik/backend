SELECT id, username, email, phone, is_verified
FROM auth_schema.users
WHERE (LOWER(username) = LOWER($1) OR LOWER(email) = LOWER($1))
  AND deleted_at IS NULL
