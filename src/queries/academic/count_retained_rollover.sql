SELECT COUNT(*)
FROM academic_schema.student_term_reports r
JOIN academic_schema.student_class_enrollments e ON e.id = r.student_enrollment_id
WHERE e.academic_year_id = $1
  AND r.academic_term_id = $2
  AND r.final_decision = 'RETAINED'
