INSERT INTO academic_schema.grade_components (
    academic_term_id, teaching_assignment_id, name, weight_percentage, max_score
)
VALUES ($1, $2, $3, $4, COALESCE($5, 100.00))
RETURNING
    id, academic_term_id, teaching_assignment_id, name,
    weight_percentage::double precision AS weight_percentage,
    max_score::double precision AS max_score
