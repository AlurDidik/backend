SELECT s.id, s.is_twin, s.sibling_group_id
FROM academic_schema.students s
WHERE s.current_status = 'ACTIVE'
  AND NOT EXISTS (
      SELECT 1 FROM academic_schema.student_class_enrollments e
      WHERE e.student_id = s.id AND e.academic_year_id = $1
  )
ORDER BY s.gender, s.religion, s.id
