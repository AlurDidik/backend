SELECT
    id, admission_period_id, track, grade_level_id,
    quota_total, quota_used,
    GREATEST(quota_total - quota_used, 0) AS quota_remaining,
    is_active
FROM academic_schema.admission_quotas
WHERE admission_period_id = $1
  AND is_active = TRUE
ORDER BY track ASC
