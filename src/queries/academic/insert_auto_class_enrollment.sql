INSERT INTO academic_schema.student_class_enrollments (
    student_id, class_room_id, academic_year_id, placement_method
)
VALUES ($1, $2, $3, 'AUTO_CRITERIA')
ON CONFLICT (student_id, academic_year_id) DO NOTHING
