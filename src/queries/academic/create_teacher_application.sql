INSERT INTO academic_schema.teacher_applications (
    vacancy_id, applicant_user_id, full_name, email, phone, nip, nuptk,
    education_level, major, years_experience, documents, notes
)
VALUES (
    $1, $2, $3, $4, $5, $6, $7,
    $8, $9, COALESCE($10, 0), COALESCE($11, '[]'::jsonb), $12
)
RETURNING id, vacancy_id, full_name, status
