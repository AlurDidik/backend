SELECT COUNT(*)
FROM auth_schema.user_sessions
WHERE user_id = $1
