SELECT
    id::text AS id,
    device_info,
    HOST(ip_address) AS ip_address,
    remember_me,
    expires_at::text AS expires_at,
    last_used_at::text AS last_used_at,
    revoked_at::text AS revoked_at,
    created_at::text AS created_at
FROM auth_schema.user_sessions
WHERE user_id = $1
ORDER BY created_at DESC, id DESC
LIMIT $2 OFFSET $3
