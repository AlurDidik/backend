SELECT
    from_status, to_status, reason,
    created_at::text AS created_at
FROM academic_schema.admission_status_history
WHERE admission_id = $1
ORDER BY id ASC
