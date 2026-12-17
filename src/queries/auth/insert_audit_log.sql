INSERT INTO auth_schema.auth_audit_logs (user_id, event_type, ip_address, user_agent)
VALUES ($1, $2, $3::inet, $4)
