SELECT
    id, code, name, subject_group,
    minimum_passing_grade::double precision AS minimum_passing_grade
FROM academic_schema.subjects
ORDER BY code ASC
