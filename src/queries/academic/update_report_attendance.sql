UPDATE academic_schema.student_term_reports
SET
    attendance_sick = $2,
    attendance_permit = $3,
    attendance_absent = $4,
    homeroom_notes = COALESCE($5, homeroom_notes)
WHERE id = $1
