SELECT password_hash
FROM auth_schema.password_histories
WHERE user_id = $1
ORDER BY created_at DESC
LIMIT 5
