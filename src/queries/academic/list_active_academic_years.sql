SELECT id, name, start_date::text AS start_date, end_date::text AS end_date, term_system, is_active
FROM academic_schema.academic_years
WHERE is_active = TRUE
ORDER BY id DESC
