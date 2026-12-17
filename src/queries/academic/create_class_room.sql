INSERT INTO academic_schema.class_rooms (
    academic_year_id, grade_level_id, homeroom_teacher_id,
    name, specialization, capacity, placement_criteria
)
VALUES ($1, $2, $3, $4, $5, COALESCE($6, 32), COALESCE($7, '{}'::jsonb))
RETURNING
    id, academic_year_id, grade_level_id, homeroom_teacher_id,
    name, specialization, capacity
