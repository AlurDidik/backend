-- MOCK DATA SEED (20 records per core domain)
-- Controlled by DB_ENABLE_MOCK_DATA=true|false in .env
-- Safe to re-run (idempotent).

BEGIN;

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- 1. 20 Mock Users (password: Password123!)
WITH creds AS (
    SELECT crypt('Password123!', gen_salt('bf', 10)) AS pwd
)
INSERT INTO auth_schema.users (
    username, email, phone, password_hash, full_name, is_active, is_verified, must_change_password
)
SELECT
    'mock_user_' || LPAD(i::text, 2, '0'),
    'mock_user_' || LPAD(i::text, 2, '0') || '@alurdidik.local',
    '08120000' || LPAD(i::text, 4, '0'),
    c.pwd,
    'Mock User ' || LPAD(i::text, 2, '0'),
    TRUE,
    TRUE,
    FALSE
FROM creds c
CROSS JOIN generate_series(1, 20) AS g(i)
ON CONFLICT (username) DO NOTHING;

-- Assign roles to the 20 mock users (mix of APPLICANT, STUDENT, TEACHER, GUARDIAN)
INSERT INTO auth_schema.user_roles (user_id, role_id)
SELECT
    u.id,
    r.id
FROM auth_schema.users u
JOIN auth_schema.roles r ON r.code = CASE
    WHEN RIGHT(u.username, 2)::int <= 5 THEN 'TEACHER'
    WHEN RIGHT(u.username, 2)::int <= 10 THEN 'STUDENT'
    WHEN RIGHT(u.username, 2)::int <= 15 THEN 'GUARDIAN'
    ELSE 'APPLICANT'
END
WHERE u.username LIKE 'mock_user_%'
ON CONFLICT (user_id, role_id) DO NOTHING;

-- 2. Academic Master Baseline (Year, Terms, Grade Levels, Subjects)
INSERT INTO academic_schema.academic_years (name, start_date, end_date, term_system, is_active)
VALUES ('2026/2027', '2026-07-01', '2027-06-30', 'SEMESTER', TRUE)
ON CONFLICT (name) DO UPDATE SET is_active = TRUE;

INSERT INTO academic_schema.academic_terms (
    academic_year_id, name, sequence_number, is_final_term, is_active, start_date, end_date
)
SELECT y.id, v.name, v.seq, v.is_final, v.is_active, v.start_date::date, v.end_date::date
FROM academic_schema.academic_years y
JOIN (VALUES
    ('Semester Ganjil 2026/2027', 1::smallint, FALSE, TRUE, '2026-07-01', '2026-12-20'),
    ('Semester Genap 2026/2027', 2::smallint, TRUE, FALSE, '2027-01-05', '2027-06-30')
) AS v(name, seq, is_final, is_active, start_date, end_date) ON TRUE
WHERE y.name = '2026/2027'
  AND NOT EXISTS (
      SELECT 1 FROM academic_schema.academic_terms t
      WHERE t.academic_year_id = y.id AND t.sequence_number = v.seq
  );

INSERT INTO academic_schema.grade_levels (level_order, name, is_graduation_level)
VALUES
    (10, 'Kelas 10', FALSE),
    (11, 'Kelas 11', FALSE),
    (12, 'Kelas 12', TRUE)
ON CONFLICT (level_order) DO NOTHING;

INSERT INTO academic_schema.subjects (code, name, subject_group, minimum_passing_grade)
VALUES
    ('MAT', 'Matematika', 'Umum', 75.00),
    ('BIN', 'Bahasa Indonesia', 'Umum', 75.00),
    ('BIG', 'Bahasa Inggris', 'Umum', 75.00),
    ('IPA', 'Ilmu Pengetahuan Alam', 'Peminatan', 75.00),
    ('IPS', 'Ilmu Pengetahuan Sosial', 'Peminatan', 75.00)
ON CONFLICT (code) DO NOTHING;

-- 3. 20 Mock Teachers
INSERT INTO academic_schema.teachers (nip, nuptk, full_name, gender, email, phone, is_active)
SELECT
    'MOCK-NIP-' || LPAD(i::text, 3, '0'),
    'MOCK-NUPTK-' || LPAD(i::text, 3, '0'),
    'Guru Mock ' || LPAD(i::text, 2, '0'),
    CASE WHEN i % 2 = 0 THEN 'P' ELSE 'L' END,
    'guru.mock' || LPAD(i::text, 2, '0') || '@alurdidik.local',
    '08130000' || LPAD(i::text, 4, '0'),
    TRUE
FROM generate_series(1, 20) AS g(i)
ON CONFLICT (nip) DO NOTHING;

-- 4. Mock Classrooms
INSERT INTO academic_schema.class_rooms (academic_year_id, grade_level_id, name, specialization, capacity)
SELECT
    y.id,
    gl.id,
    v.name,
    v.spec,
    32
FROM academic_schema.academic_years y
JOIN (VALUES
    (10, 'X-A', 'IPA'),
    (10, 'X-B', 'IPS'),
    (11, 'XI-A', 'IPA'),
    (11, 'XI-B', 'IPS'),
    (12, 'XII-A', 'IPA'),
    (12, 'XII-B', 'IPS')
) AS v(level_order, name, spec) ON TRUE
JOIN academic_schema.grade_levels gl ON gl.level_order = v.level_order
WHERE y.name = '2026/2027'
  AND NOT EXISTS (
      SELECT 1 FROM academic_schema.class_rooms c
      WHERE c.academic_year_id = y.id AND c.name = v.name
  );

-- 5. Active PPDB Admission Period & Quotas
INSERT INTO academic_schema.admission_periods (
    academic_year_id, name, grade_level_id, admission_type,
    registration_start_at, registration_end_at, is_active
)
SELECT
    y.id,
    'PPDB 2026/2027 Gelombang 1',
    gl.id,
    'PPDB',
    NOW() - INTERVAL '7 days',
    NOW() + INTERVAL '60 days',
    TRUE
FROM academic_schema.academic_years y
JOIN academic_schema.grade_levels gl ON gl.level_order = 10
WHERE y.name = '2026/2027'
  AND NOT EXISTS (
      SELECT 1 FROM academic_schema.admission_periods ap
      WHERE ap.academic_year_id = y.id AND ap.name = 'PPDB 2026/2027 Gelombang 1'
  );

INSERT INTO academic_schema.admission_quotas (admission_period_id, track, grade_level_id, quota_total, quota_used, is_active)
SELECT
    ap.id,
    v.track,
    gl.id,
    v.quota_total,
    0,
    TRUE
FROM academic_schema.admission_periods ap
JOIN academic_schema.grade_levels gl ON gl.level_order = 10
JOIN (VALUES
    ('ZONASI', 60),
    ('PRESTASI', 30),
    ('AFIRMASI', 20),
    ('PERPINDAHAN', 10),
    ('REGULER', 40)
) AS v(track, quota_total) ON TRUE
WHERE ap.name = 'PPDB 2026/2027 Gelombang 1'
ON CONFLICT (admission_period_id, track, grade_level_id) DO NOTHING;

-- 6. 20 Mock PPDB Admissions + Documents + Status History
INSERT INTO academic_schema.admissions (
    registration_number, academic_year_id, admission_period_id, target_grade_level_id,
    full_name, gender, religion, birth_place, birth_date, previous_school,
    nisn, national_id, admission_track, is_twin, status, notes
)
SELECT
    'PPDB-MOCK-' || LPAD(i::text, 3, '0'),
    y.id,
    ap.id,
    gl.id,
    'Calon Siswa Mock ' || LPAD(i::text, 2, '0'),
    CASE WHEN i % 2 = 0 THEN 'P' ELSE 'L' END,
    'Islam',
    'Jakarta',
    DATE '2011-01-01' + (i * 15),
    'SMP Negeri ' || ((i % 5) + 1) || ' Mock',
    '00991000' || LPAD(i::text, 2, '0'),
    '31740000000000' || LPAD(i::text, 2, '0'),
    CASE (i % 5)
        WHEN 0 THEN 'ZONASI'
        WHEN 1 THEN 'PRESTASI'
        WHEN 2 THEN 'AFIRMASI'
        WHEN 3 THEN 'PERPINDAHAN'
        ELSE 'REGULER'
    END,
    FALSE,
    CASE (i % 4)
        WHEN 0 THEN 'PENDING'
        WHEN 1 THEN 'VERIFIED'
        WHEN 2 THEN 'ACCEPTED'
        ELSE 'PENDING'
    END,
    'Mock PPDB entry #' || i
FROM generate_series(1, 20) AS g(i)
CROSS JOIN (SELECT id FROM academic_schema.academic_years WHERE name = '2026/2027' LIMIT 1) y
CROSS JOIN (SELECT id FROM academic_schema.admission_periods WHERE name = 'PPDB 2026/2027 Gelombang 1' LIMIT 1) ap
CROSS JOIN (SELECT id FROM academic_schema.grade_levels WHERE level_order = 10 LIMIT 1) gl
ON CONFLICT (registration_number) DO NOTHING;

INSERT INTO academic_schema.admission_documents (admission_id, document_type, file_url, verification_status, notes)
SELECT
    a.id,
    'KARTU_KELUARGA',
    'https://files.alurdidik.local/mock/' || a.registration_number || '-kk.pdf',
    CASE WHEN a.status = 'PENDING' THEN 'PENDING' ELSE 'VERIFIED' END,
    'Mock document'
FROM academic_schema.admissions a
WHERE a.registration_number LIKE 'PPDB-MOCK-%'
  AND NOT EXISTS (
      SELECT 1 FROM academic_schema.admission_documents d
      WHERE d.admission_id = a.id AND d.document_type = 'KARTU_KELUARGA'
  );

INSERT INTO academic_schema.admission_status_history (admission_id, from_status, to_status, reason)
SELECT
    a.id,
    NULL,
    a.status,
    'Mock initial status'
FROM academic_schema.admissions a
WHERE a.registration_number LIKE 'PPDB-MOCK-%'
  AND NOT EXISTS (
      SELECT 1 FROM academic_schema.admission_status_history h
      WHERE h.admission_id = a.id
  );

-- 7. 20 Mock Students + Class Enrollments
INSERT INTO academic_schema.students (
    nis, nisn, full_name, gender, birth_place, birth_date, religion,
    address, guardian_name, guardian_phone, is_twin, entry_year_id, current_status
)
SELECT
    'MOCK-NIS-' || LPAD(i::text, 3, '0'),
    '00990000' || LPAD(i::text, 2, '0'),
    'Siswa Mock ' || LPAD(i::text, 2, '0'),
    CASE WHEN i % 2 = 0 THEN 'P' ELSE 'L' END,
    'Bandung',
    DATE '2010-05-01' + (i * 10),
    'Islam',
    'Jl. Pendidikan No. ' || i,
    'Orang Tua Mock ' || LPAD(i::text, 2, '0'),
    '08150000' || LPAD(i::text, 4, '0'),
    FALSE,
    y.id,
    'ACTIVE'
FROM generate_series(1, 20) AS g(i)
CROSS JOIN (SELECT id FROM academic_schema.academic_years WHERE name = '2026/2027' LIMIT 1) y
ON CONFLICT (nis) DO NOTHING;

INSERT INTO academic_schema.student_class_enrollments (
    student_id, class_room_id, academic_year_id, placement_method
)
SELECT
    s.id,
    CASE WHEN RIGHT(s.nis, 2)::int % 2 = 0 THEN cr_b.id ELSE cr_a.id END,
    y.id,
    'MANUAL'
FROM academic_schema.students s
CROSS JOIN (SELECT id FROM academic_schema.academic_years WHERE name = '2026/2027' LIMIT 1) y
CROSS JOIN (SELECT id FROM academic_schema.class_rooms WHERE name = 'X-A' LIMIT 1) cr_a
CROSS JOIN (SELECT id FROM academic_schema.class_rooms WHERE name = 'X-B' LIMIT 1) cr_b
WHERE s.nis LIKE 'MOCK-NIS-%'
ON CONFLICT (student_id, academic_year_id) DO NOTHING;

COMMIT;
