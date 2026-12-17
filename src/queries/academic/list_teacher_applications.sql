SELECT
    id, vacancy_id, full_name, email, phone,
    education_level, major, years_experience, status
FROM academic_schema.teacher_applications
WHERE ($1::bigint IS NULL OR vacancy_id = $1)
  AND ($2::text IS NULL OR status = UPPER($2))
ORDER BY id DESC
