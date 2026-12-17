SELECT
    s.revoked_at IS NULL
    AND s.replaced_by_session_id IS NULL
    AND s.expires_at > NOW()
    AND u.is_active
    AND u.deleted_at IS NULL
FROM auth_schema.user_sessions s
JOIN auth_schema.users u ON u.id = s.user_id
WHERE s.id = $1 AND s.user_id = $2
