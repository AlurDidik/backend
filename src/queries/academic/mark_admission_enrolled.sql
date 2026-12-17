UPDATE academic_schema.admissions
SET status = 'ENROLLED', enrolled_at = NOW()
WHERE id = $1
