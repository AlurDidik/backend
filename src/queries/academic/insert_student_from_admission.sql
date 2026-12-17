INSERT INTO academic_schema.students (
    user_id, admission_id, nis, nisn, full_name, gender, birth_place,
    birth_date, religion, address, guardian_name, guardian_phone,
    is_twin, sibling_group_id, entry_year_id
)
SELECT
    a.applicant_user_id, a.id, $2, COALESCE($3, a.nisn), a.full_name, a.gender, a.birth_place,
    a.birth_date, a.religion, $4, $5, $6,
    a.is_twin, a.sibling_group_id, $7
FROM academic_schema.admissions a
WHERE a.id = $1
RETURNING id, nis
