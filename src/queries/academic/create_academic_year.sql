INSERT INTO academic_schema.academic_years (name, start_date, end_date, term_system, is_active)
VALUES ($1, $2::date, $3::date, UPPER($4), COALESCE($5, FALSE))
RETURNING
    id, name, start_date::text AS start_date, end_date::text AS end_date,
    term_system, is_active
