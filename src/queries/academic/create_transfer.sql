INSERT INTO academic_schema.student_transfers (
    admission_id, student_id, origin_school_name, origin_nisn, transfer_date,
    target_academic_year_id, target_academic_term_id, target_grade_level_id,
    target_class_room_id, notes
)
VALUES ($1, $2, $3, $4, $5::date, $6, $7, $8, $9, $10)
RETURNING id, origin_school_name, target_academic_year_id, status
