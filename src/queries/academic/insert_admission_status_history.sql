INSERT INTO academic_schema.admission_status_history (
    admission_id, from_status, to_status, reason, actor_user_id
)
VALUES ($1, $2, $3, $4, $5)
