SELECT
    id, academic_year_id, name, sequence_number, is_final_term, is_active,
    start_date::text AS start_date, end_date::text AS end_date
FROM academic_schema.academic_terms
WHERE ($1::bigint IS NULL OR academic_year_id = $1)
ORDER BY sequence_number ASC
