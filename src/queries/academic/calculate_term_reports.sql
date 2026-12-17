WITH averages AS (
    SELECT
        e.id AS student_enrollment_id,
        ROUND(AVG(sts.final_score), 2) AS avg_score
    FROM academic_schema.student_class_enrollments e
    JOIN academic_schema.subject_term_summaries sts
        ON sts.student_enrollment_id = e.id AND sts.academic_term_id = $1
    WHERE e.class_room_id = $2
    GROUP BY e.id
),
ranked AS (
    SELECT
        student_enrollment_id,
        avg_score,
        RANK() OVER (ORDER BY avg_score DESC)::smallint AS class_rank
    FROM averages
)
INSERT INTO academic_schema.student_term_reports (
    academic_term_id, student_enrollment_id, average_score, class_rank
)
SELECT $1, student_enrollment_id, avg_score, class_rank
FROM ranked
ON CONFLICT (academic_term_id, student_enrollment_id)
DO UPDATE SET
    average_score = EXCLUDED.average_score,
    class_rank = EXCLUDED.class_rank,
    updated_at = NOW()
