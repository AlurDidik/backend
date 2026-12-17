UPDATE auth_schema.password_reset_tokens
SET used_at = NOW()
WHERE id = $1
