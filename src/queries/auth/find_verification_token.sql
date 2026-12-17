SELECT id, user_id, expires_at, verified_at
FROM auth_schema.verification_tokens
WHERE token_hash = $1
