SELECT
    id, registration_number, academic_year_id, full_name,
    gender::text AS gender, admission_track, status,
    target_grade_level_id, target_class_room_id,
    submitted_at::text AS submitted_at
FROM academic_schema.admissions
WHERE id = $1
