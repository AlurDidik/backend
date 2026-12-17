INSERT INTO academic_schema.student_grades (
    grade_component_id, student_enrollment_id, score, teacher_notes
)
VALUES ($1, $2, $3, $4)
ON CONFLICT (grade_component_id, student_enrollment_id)
DO UPDATE SET score = EXCLUDED.score, teacher_notes = EXCLUDED.teacher_notes, updated_at = NOW()
RETURNING
    id, grade_component_id, student_enrollment_id,
    score::double precision AS score, teacher_notes
