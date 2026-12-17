SELECT id, user_id, refresh_token_hash, revoked_at, expires_at, replaced_by_session_id, remember_me
FROM auth_schema.user_sessions
WHERE refresh_token_hash = $1
