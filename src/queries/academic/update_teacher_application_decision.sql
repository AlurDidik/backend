UPDATE academic_schema.teacher_applications
SET status = $2, notes = COALESCE($3, notes),
    decided_by = COALESCE($4, decided_by), decided_at = NOW()
WHERE id = $1
RETURNING id, vacancy_id, full_name, status
