INSERT INTO academic_schema.teacher_application_status_history (
    teacher_application_id, from_status, to_status, reason, actor_user_id
)
VALUES ($1, $2, $3, $4, $5)
