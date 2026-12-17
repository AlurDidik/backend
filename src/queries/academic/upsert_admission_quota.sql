INSERT INTO academic_schema.admission_quotas (
    admission_period_id, track, grade_level_id, quota_total
)
VALUES ($1, $2, $3, $4)
ON CONFLICT (admission_period_id, track, grade_level_id)
DO UPDATE SET quota_total = EXCLUDED.quota_total, updated_at = NOW()
RETURNING id, admission_period_id, track, grade_level_id, quota_total, quota_used
