INSERT INTO academic_schema.admission_periods (
    academic_year_id, name, grade_level_id, admission_type,
    registration_start_at, registration_end_at, verification_end_at,
    announcement_at, enrollment_deadline_at
)
VALUES (
    $1, $2, $3, COALESCE($4, 'PPDB'),
    $5::timestamptz, $6::timestamptz, $7::timestamptz,
    $8::timestamptz, $9::timestamptz
)
RETURNING id, academic_year_id, name, admission_type, is_active
