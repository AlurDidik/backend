INSERT INTO academic_schema.transfer_grade_conversions (
    transfer_id, subject_id, source_score, converted_score, source_term_name, notes
)
VALUES ($1, $2, $3, $4, $5, $6)
RETURNING id
