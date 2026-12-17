SELECT
    id, registration_number, academic_year_id, full_name,
    gender::text AS gender, admission_track, status,
    target_grade_level_id, target_class_room_id,
    submitted_at::text AS submitted_at
FROM academic_schema.admissions
WHERE ($1::bigint IS NULL OR academic_year_id = $1)
  AND ($2::text IS NULL OR status = UPPER($2))
ORDER BY id DESC
