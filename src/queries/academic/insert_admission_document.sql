INSERT INTO academic_schema.admission_documents (
    admission_id, document_type, file_url, notes
)
VALUES ($1, $2, $3, $4)
RETURNING id, admission_id, document_type, file_url, verification_status
