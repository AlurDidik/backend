UPDATE academic_schema.admissions
SET status = $2, decision_reason = COALESCE($3, decision_reason),
    verified_by = COALESCE($4, verified_by),
    verified_at = CASE WHEN $2 = 'VERIFIED' THEN NOW() ELSE verified_at END
WHERE id = $1
RETURNING id, registration_number, status
