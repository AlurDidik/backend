UPDATE academic_schema.student_transfers
SET
    status = UPPER($2),
    documents_verified = COALESCE($3, documents_verified),
    notes = COALESCE($4, notes)
WHERE id = $1
RETURNING
    id, admission_id, student_id, origin_school_name, origin_nisn,
    target_academic_year_id, target_grade_level_id, target_class_room_id,
    documents_verified, status, notes
