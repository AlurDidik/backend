SELECT
    c.id,
    c.name,
    c.grade_level_id,
    c.capacity,
    COUNT(e.id) AS enrolled_count,
    GREATEST(c.capacity::bigint - COUNT(e.id), 0) AS available_seats
FROM academic_schema.class_rooms c
LEFT JOIN academic_schema.student_class_enrollments e
    ON e.class_room_id = c.id AND e.academic_year_id = c.academic_year_id
WHERE c.academic_year_id = $1
  AND ($2::smallint IS NULL OR c.grade_level_id = $2)
GROUP BY c.id
ORDER BY c.name ASC
