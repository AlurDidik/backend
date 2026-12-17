SELECT id, academic_year_id, class_room_id, subject_id, teacher_id
FROM academic_schema.teaching_assignments
WHERE ($1::bigint IS NULL OR academic_year_id = $1)
ORDER BY id DESC
