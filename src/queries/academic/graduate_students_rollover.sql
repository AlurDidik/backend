UPDATE academic_schema.students s
SET
    current_status = 'GRADUATED',
    graduation_year_id = $1,
    graduated_at = CURRENT_DATE,
    certificate_number = COALESCE(s.certificate_number, 'SKL-' || s.id::text || '-' || $1::text)
FROM academic_schema.student_class_enrollments e
JOIN academic_schema.student_term_reports r ON r.student_enrollment_id = e.id
WHERE e.student_id = s.id
  AND e.academic_year_id = $1
  AND r.academic_term_id = $2
  AND r.final_decision = 'GRADUATED'
