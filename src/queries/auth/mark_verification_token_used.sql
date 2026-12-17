UPDATE auth_schema.verification_tokens
SET verified_at = NOW()
WHERE id = $1
