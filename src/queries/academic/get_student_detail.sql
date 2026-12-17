SELECT
    s.id, s.nis, s.nisn, s.full_name, s.gender::text AS gender, s.birth_place,
    s.birth_date::text AS birth_date, s.religion, s.address,
    s.guardian_name, s.guardian_phone, s.current_status,
    s.graduated_at::text AS graduated_at, s.certificate_number,
    a.registration_number,
    ey.name AS entry_year_name,
    gy.name AS graduation_year_name
FROM academic_schema.students s
LEFT JOIN academic_schema.admissions a ON a.id = s.admission_id
LEFT JOIN academic_schema.academic_years ey ON ey.id = s.entry_year_id
LEFT JOIN academic_schema.academic_years gy ON gy.id = s.graduation_year_id
WHERE s.id = $1
