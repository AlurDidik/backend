-- ============================================================================
-- MIGRATION: Create auth_schema.menus and auth_schema.role_menus
-- ============================================================================

CREATE TABLE IF NOT EXISTS auth_schema.menus (
    id SMALLSERIAL PRIMARY KEY,
    code VARCHAR(60) NOT NULL UNIQUE,
    label VARCHAR(100) NOT NULL,
    path VARCHAR(150) NOT NULL,
    icon VARCHAR(60) NOT NULL DEFAULT 'circle',
    menu_group VARCHAR(60) NOT NULL DEFAULT 'Umum',
    sort_order SMALLINT NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS auth_schema.role_menus (
    role_id SMALLINT NOT NULL REFERENCES auth_schema.roles(id) ON DELETE CASCADE,
    menu_id SMALLINT NOT NULL REFERENCES auth_schema.menus(id) ON DELETE CASCADE,
    PRIMARY KEY (role_id, menu_id)
);

CREATE INDEX IF NOT EXISTS idx_auth_role_menus_menu ON auth_schema.role_menus(menu_id);

-- Seed default menus
INSERT INTO auth_schema.menus (code, label, path, icon, menu_group, sort_order) VALUES
    ('dashboard', 'Dashboard', '/dashboard', 'layout-dashboard', 'Umum', 1),
    ('admin_roles', 'Kelola Role', '/admin/roles', 'shield', 'Administrasi', 10),
    ('academic_years', 'Tahun Ajaran & Periode', '/akademik/tahun-ajaran', 'calendar', 'Akademik', 20),
    ('ppdb', 'Penerimaan Siswa (PPDB)', '/ppdb', 'user-plus', 'Penerimaan', 30),
    ('transfers', 'Siswa Pindahan (Mutasi)', '/mutasi', 'arrow-left-right', 'Penerimaan', 31),
    ('teacher_recruitment', 'Rekrutmen Guru', '/rekrutmen-guru', 'briefcase', 'Kepegawaian', 32),
    ('class_rooms', 'Rombongan Belajar', '/kelas', 'school', 'Akademik', 40),
    ('students', 'Data Siswa', '/siswa', 'users', 'Akademik', 41),
    ('teachers', 'Data Guru', '/guru', 'graduation-cap', 'Akademik', 42),
    ('my_classes', 'Kelas Ampuan', '/kelas-ampuan', 'book-open', 'Pengajaran', 50),
    ('grade_components', 'Komponen Penilaian', '/penilaian/komponen', 'sliders', 'Penilaian', 51),
    ('student_grades', 'Input Nilai Siswa', '/penilaian/nilai', 'clipboard-check', 'Penilaian', 52),
    ('homeroom_class', 'Kelas Perwalian', '/wali-kelas', 'users', 'Perwalian', 60),
    ('attendance', 'Rekap Absensi', '/wali-kelas/absensi', 'calendar-check', 'Perwalian', 61),
    ('reports', 'Rapor & Kelulusan', '/rapor', 'file-text', 'Evaluasi', 70),
    ('my_class_info', 'Kelas & Pengajar', '/siswa/kelas', 'school', 'Akademik', 80),
    ('my_grades', 'Progres Nilai', '/siswa/nilai', 'bar-chart', 'Akademik', 81),
    ('my_reports', 'Rapor Digital', '/siswa/rapor', 'file-text', 'Akademik', 82),
    ('child_progress', 'Progres Belajar Anak', '/wali/progres', 'bar-chart', 'Pemantauan', 90),
    ('child_reports', 'Rapor Anak', '/wali/rapor', 'file-text', 'Pemantauan', 91),
    ('ppdb_registration', 'Pendaftaran PPDB', '/ppdb/daftar', 'user-plus', 'PPDB', 100),
    ('ppdb_status', 'Status Seleksi PPDB', '/ppdb/status', 'check-circle', 'PPDB', 101),
    ('account', 'Pengaturan Akun', '/akun', 'user-cog', 'Umum', 999)
ON CONFLICT (code) DO NOTHING;

-- Seed default role -> menu mappings
INSERT INTO auth_schema.role_menus (role_id, menu_id)
SELECT r.id, m.id
FROM auth_schema.roles r
JOIN auth_schema.menus m ON (
    (r.code = 'ADMIN' AND m.code IN ('dashboard','admin_roles','academic_years','ppdb','transfers','teacher_recruitment','class_rooms','students','teachers','reports','account'))
    OR (r.code = 'OPERATOR' AND m.code IN ('dashboard','academic_years','ppdb','transfers','teacher_recruitment','class_rooms','students','teachers','account'))
    OR (r.code = 'TEACHER' AND m.code IN ('dashboard','my_classes','grade_components','student_grades','account'))
    OR (r.code = 'HOMEROOM_TEACHER' AND m.code IN ('dashboard','homeroom_class','attendance','reports','account'))
    OR (r.code = 'STUDENT' AND m.code IN ('dashboard','my_class_info','my_grades','my_reports','account'))
    OR (r.code = 'GUARDIAN' AND m.code IN ('dashboard','child_progress','child_reports','account'))
    OR (r.code = 'APPLICANT' AND m.code IN ('dashboard','ppdb_registration','ppdb_status','account'))
)
ON CONFLICT (role_id, menu_id) DO NOTHING;
