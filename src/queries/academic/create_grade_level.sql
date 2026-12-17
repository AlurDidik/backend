INSERT INTO academic_schema.grade_levels (level_order, name, is_graduation_level)
VALUES ($1, $2, COALESCE($3, FALSE))
RETURNING id, level_order, name, is_graduation_level
