INSERT INTO auth_schema.user_sessions (id, user_id, refresh_token_hash, device_info, ip_address, expires_at, last_used_at, remember_me)
VALUES ($1, $2, $3, $4, $5::inet, $6, NOW(), $7)
