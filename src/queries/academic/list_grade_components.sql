SELECT
    id, academic_term_id, teaching_assignment_id, name,
    weight_percentage::double precision AS weight_percentage,
    max_score::double precision AS max_score
FROM academic_schema.grade_components
WHERE ($1::bigint IS NULL OR academic_term_id = $1)
  AND ($2::bigint IS NULL OR teaching_assignment_id = $2)
ORDER BY id ASC
