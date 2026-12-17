INSERT INTO academic_schema.subject_term_summaries (
    academic_term_id, teaching_assignment_id, student_enrollment_id,
    final_score, predicate, is_passed
)
SELECT
    $1,
    $2,
    sg.student_enrollment_id,
    ROUND(SUM(sg.score * gc.weight_percentage / 100.0), 2) AS final_score,
    CASE
        WHEN SUM(sg.score * gc.weight_percentage / 100.0) >= 90 THEN 'A'
        WHEN SUM(sg.score * gc.weight_percentage / 100.0) >= 80 THEN 'B'
        WHEN SUM(sg.score * gc.weight_percentage / 100.0) >= 70 THEN 'C'
        ELSE 'D'
    END AS predicate,
    SUM(sg.score * gc.weight_percentage / 100.0) >= s.minimum_passing_grade AS is_passed
FROM academic_schema.student_grades sg
JOIN academic_schema.grade_components gc ON gc.id = sg.grade_component_id
JOIN academic_schema.teaching_assignments ta ON ta.id = gc.teaching_assignment_id
JOIN academic_schema.subjects s ON s.id = ta.subject_id
WHERE gc.academic_term_id = $1 AND gc.teaching_assignment_id = $2
GROUP BY sg.student_enrollment_id, s.minimum_passing_grade
ON CONFLICT (academic_term_id, teaching_assignment_id, student_enrollment_id)
DO UPDATE SET
    final_score = EXCLUDED.final_score,
    predicate = EXCLUDED.predicate,
    is_passed = EXCLUDED.is_passed,
    updated_at = NOW()
