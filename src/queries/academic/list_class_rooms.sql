SELECT
    id, academic_year_id, grade_level_id, homeroom_teacher_id,
    name, specialization, capacity
FROM academic_schema.class_rooms
WHERE ($1::bigint IS NULL OR academic_year_id = $1)
ORDER BY name ASC
