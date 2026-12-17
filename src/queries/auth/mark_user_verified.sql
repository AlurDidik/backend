UPDATE auth_schema.users
SET is_verified = TRUE
WHERE id = $1
