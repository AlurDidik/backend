INSERT INTO auth_schema.password_histories (user_id, password_hash, changed_by_user_id, change_reason)
VALUES ($1, $2, $1, 'FORGOT_PASSWORD')
