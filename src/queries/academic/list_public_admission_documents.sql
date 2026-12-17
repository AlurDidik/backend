SELECT
    id, document_type, file_url, verification_status, notes,
    created_at::text AS created_at
FROM academic_schema.admission_documents
WHERE admission_id = $1
ORDER BY id ASC
