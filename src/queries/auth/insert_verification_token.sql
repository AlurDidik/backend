INSERT INTO auth_schema.verification_tokens (user_id, token_hash, channel, target, expires_at)
VALUES ($1, $2, $3, $4, $5)
