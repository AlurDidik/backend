SELECT COUNT(*)
FROM auth_schema.auth_audit_logs
WHERE ($1::bigint IS NULL OR user_id = $1)
  AND ($2::text IS NULL OR event_type = $2)
