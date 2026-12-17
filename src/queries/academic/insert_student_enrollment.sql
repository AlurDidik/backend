INSERT INTO academic_schema.student_class_enrollments (
    student_id, class_room_id, academic_year_id, placement_method
)
VALUES ($1, $2, $3, $4)
RETURNING id
