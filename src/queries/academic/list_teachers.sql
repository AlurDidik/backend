SELECT
    id, user_id, nip, nuptk, full_name, gender::text AS gender,
    email, phone, is_active
FROM academic_schema.teachers
ORDER BY full_name ASC
