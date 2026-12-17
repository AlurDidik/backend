UPDATE academic_schema.student_term_reports
SET is_published = $2, decided_by_teacher_id = $3, decided_at = NOW()
WHERE id = $1
