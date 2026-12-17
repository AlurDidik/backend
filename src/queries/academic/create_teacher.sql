INSERT INTO academic_schema.teachers (user_id, nip, nuptk, full_name, gender, email, phone)
VALUES ($1, $2, $3, $4, $5, $6, $7)
RETURNING
    id, user_id, nip, nuptk, full_name, gender::text AS gender,
    email, phone, is_active
