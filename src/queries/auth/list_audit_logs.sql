SELECT
    id,
    user_id,
    event_type,
    HOST(ip_address) AS ip_address,
    user_agent,
    created_at::text AS created_at
FROM auth_schema.auth_audit_logs
WHERE ($1::bigint IS NULL OR user_id = $1)
  AND ($2::text IS NULL OR event_type = $2)
ORDER BY created_at DESC, id DESC
LIMIT $3 OFFSET $4
