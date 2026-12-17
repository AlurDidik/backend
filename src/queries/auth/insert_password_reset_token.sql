INSERT INTO auth_schema.password_reset_tokens (user_id, token_hash, channel, expires_at, requested_ip)
VALUES ($1, $2, $3, $4, $5::inet)
