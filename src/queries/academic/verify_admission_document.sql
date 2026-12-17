UPDATE academic_schema.admission_documents
SET
    verification_status = UPPER($2),
    verified_by = COALESCE($3, verified_by),
    verified_at = NOW(),
    notes = COALESCE($4, notes)
WHERE id = $1
RETURNING
    id, admission_id, document_type, verification_status,
    verified_at::text AS verified_at, notes
