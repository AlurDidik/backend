INSERT INTO auth_schema.users (username, email, phone, password_hash, full_name)
VALUES ($1, $2, $3, $4, $5)
RETURNING id, username
