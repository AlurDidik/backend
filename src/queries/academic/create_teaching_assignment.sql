INSERT INTO academic_schema.teaching_assignments (
    academic_year_id, class_room_id, subject_id, teacher_id
)
VALUES ($1, $2, $3, $4)
RETURNING id, academic_year_id, class_room_id, subject_id, teacher_id
