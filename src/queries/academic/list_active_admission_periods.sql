SELECT
    id, academic_year_id, name, grade_level_id, admission_type,
    registration_start_at::text AS registration_start_at,
    registration_end_at::text AS registration_end_at,
    is_active
FROM academic_schema.admission_periods
WHERE is_active = TRUE
  AND ($1::bigint IS NULL OR academic_year_id = $1)
ORDER BY id DESC
