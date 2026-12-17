SELECT
    r.id,
    r.average_score::double precision AS average_score,
    r.class_rank,
    r.attendance_sick,
    r.attendance_permit,
    r.attendance_absent,
    r.homeroom_notes,
    r.final_decision,
    r.is_published,
    t.name AS term_name,
    y.name AS academic_year_name
FROM academic_schema.student_term_reports r
JOIN academic_schema.student_class_enrollments e ON e.id = r.student_enrollment_id
JOIN academic_schema.academic_terms t ON t.id = r.academic_term_id
JOIN academic_schema.academic_years y ON y.id = t.academic_year_id
WHERE e.student_id = $1 AND r.academic_term_id = $2
