UPDATE auth_schema.user_sessions
SET revoked_at = NOW(), replaced_by_session_id = $2
WHERE id = $1
