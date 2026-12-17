UPDATE auth_schema.users
SET password_hash = $2, password_changed_at = NOW(), must_change_password = FALSE
WHERE id = $1
