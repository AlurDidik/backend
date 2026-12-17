INSERT INTO academic_schema.teacher_vacancies (
    academic_year_id, subject_id, grade_level_id, position_title,
    employment_type, quota, required_documents, opened_at
)
VALUES (
    $1, $2, $3, $4,
    COALESCE($5, 'CONTRACT'), COALESCE($6, 1), COALESCE($7, '[]'::jsonb), NOW()
)
RETURNING id, academic_year_id, position_title, employment_type, quota, status
