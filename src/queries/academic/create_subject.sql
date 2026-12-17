INSERT INTO academic_schema.subjects (code, name, subject_group, minimum_passing_grade)
VALUES ($1, $2, $3, COALESCE($4, 75.00))
RETURNING
    id, code, name, subject_group,
    minimum_passing_grade::double precision AS minimum_passing_grade
