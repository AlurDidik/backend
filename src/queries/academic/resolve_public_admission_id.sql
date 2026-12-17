SELECT id
FROM academic_schema.admissions
WHERE UPPER(registration_number) = $1
