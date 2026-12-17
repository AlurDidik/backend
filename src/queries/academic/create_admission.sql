INSERT INTO academic_schema.admissions (
    applicant_user_id, registration_number, academic_year_id, admission_period_id,
    target_grade_level_id, target_class_room_id, full_name, gender, religion,
    birth_place, birth_date, previous_school, nisn, national_id,
    admission_track, is_twin, sibling_group_id, criteria_scores, notes
)
VALUES (
    $1, $2, $3, $4,
    $5, $6, $7, $8, $9,
    $10, $11::date, $12, $13, $14,
    $15, COALESCE($16, FALSE), $17, COALESCE($18, '{}'::jsonb), $19
)
RETURNING id, registration_number, status
