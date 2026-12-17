SELECT
    id, registration_number, academic_year_id, admission_period_id,
    full_name, admission_track, status, target_grade_level_id,
    submitted_at::text AS submitted_at
FROM academic_schema.admissions
WHERE UPPER(registration_number) = $1
