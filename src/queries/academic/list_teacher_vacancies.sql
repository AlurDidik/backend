SELECT
    id, academic_year_id, subject_id, grade_level_id,
    position_title, employment_type, quota, status
FROM academic_schema.teacher_vacancies
WHERE ($1::bigint IS NULL OR academic_year_id = $1)
  AND ($2::text IS NULL OR status = UPPER($2))
ORDER BY id DESC
