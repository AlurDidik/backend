SELECT
    id, admission_id, student_id, origin_school_name, origin_nisn,
    target_academic_year_id, target_grade_level_id, target_class_room_id,
    documents_verified, status, notes
FROM academic_schema.student_transfers
WHERE ($1::bigint IS NULL OR target_academic_year_id = $1)
  AND ($2::text IS NULL OR status = UPPER($2))
ORDER BY id DESC
