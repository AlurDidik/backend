INSERT INTO academic_schema.academic_terms (
    academic_year_id, name, sequence_number, is_final_term, is_active, start_date, end_date
)
VALUES ($1, $2, $3, COALESCE($4, FALSE), COALESCE($5, FALSE), $6::date, $7::date)
RETURNING
    id, academic_year_id, name, sequence_number, is_final_term, is_active,
    start_date::text AS start_date, end_date::text AS end_date
