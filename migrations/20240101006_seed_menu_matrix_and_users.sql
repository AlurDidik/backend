-- DEV SEED: richer menu/submenu tree, optimized role-permission matrix, and sample users
-- Safe to re-run (idempotent upserts; rebuilds role_menus/role_permissions for listed roles).
BEGIN;

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- Ensure base roles exist (idempotent)
INSERT INTO auth_schema.roles (code, name, description) VALUES
('ADMIN', 'Administrator', 'Full system access'),
('OPERATOR', 'Academic Operator', 'Academic operations and admissions'),
('TEACHER', 'Teacher', 'Teaching and grading'),
('HOMEROOM_TEACHER', 'Homeroom Teacher', 'Homeroom, attendance, and reports'),
('STUDENT', 'Student', 'Student self-service'),
('GUARDIAN', 'Guardian / Parent', 'Guardian monitoring'),
('APPLICANT', 'PPDB Applicant', 'PPDB applicant access')
ON CONFLICT (code) DO NOTHING;

-- Add richer menu structure (parents + submenus)
INSERT INTO auth_schema.menus (code, label, path, icon, menu_group, sort_order, parent_id, is_active)
VALUES
('admin_users', 'Manajemen User', '/admin/users', 'users', 'Administrasi', 11, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_permissions', 'Matrix Permission', '/admin/permissions', 'key-round', 'Administrasi', 12, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_audit_logs', 'Audit Log', '/admin/audit-logs', 'scroll-text', 'Administrasi', 13, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_menus', 'Manajemen Menu', '/admin/menus', 'list-tree', 'Administrasi', 14, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_sessions', 'Sesi Aktif', '/admin/sessions', 'monitor-smartphone', 'Administrasi', 15, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_settings', 'Pengaturan Sistem', '/admin/settings', 'settings', 'Administrasi', 16, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),

('ppdb_periods', 'Periode & Kuota PPDB', '/ppdb/periode', 'calendar-range', 'Penerimaan', 30, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_applications', 'Daftar Pendaftar', '/ppdb/pendaftar', 'file-input', 'Penerimaan', 31, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_documents', 'Verifikasi Dokumen', '/ppdb/dokumen', 'file-check-2', 'Penerimaan', 32, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_enrollments', 'Daftar Ulang & Penempatan', '/ppdb/daftar-ulang', 'user-check', 'Penerimaan', 33, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),

('transfers_requests', 'Pengajuan Mutasi', '/mutasi/pengajuan', 'arrow-right-left', 'Penerimaan', 34, (SELECT id FROM auth_schema.menus WHERE code='transfers'), true),
('transfers_conversions', 'Konversi Nilai Mutasi', '/mutasi/konversi', 'file-diff', 'Penerimaan', 35, (SELECT id FROM auth_schema.menus WHERE code='transfers'), true),
('teacher_vacancies', 'Lowongan Guru', '/rekrutmen-guru/lowongan', 'megaphone', 'Kepegawaian', 36, (SELECT id FROM auth_schema.menus WHERE code='teacher_recruitment'), true),
('teacher_applications', 'Lamaran Guru', '/rekrutmen-guru/lamaran', 'inbox', 'Kepegawaian', 37, (SELECT id FROM auth_schema.menus WHERE code='teacher_recruitment'), true),

('academic_terms', 'Tahun Ajaran & Term', '/akademik/term', 'calendar-days', 'Akademik', 21, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),
('grade_levels', 'Tingkat / Jenjang Kelas', '/akademik/jenjang', 'layers', 'Akademik', 22, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),
('subjects', 'Mata Pelajaran', '/akademik/mapel', 'book-copy', 'Akademik', 23, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),
('teaching_assignments', 'Penugasan Mengajar', '/akademik/penugasan', 'clipboard-list', 'Akademik', 24, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),

('class_schedule', 'Jadwal & Kapasitas Kelas', '/kelas/kapasitas', 'layout-grid', 'Akademik', 43, (SELECT id FROM auth_schema.menus WHERE code='class_rooms'), true),
('class_auto_assign', 'Penempatan Kelas Otomatis', '/kelas/penempatan', 'wand-sparkles', 'Akademik', 44, (SELECT id FROM auth_schema.menus WHERE code='class_rooms'), true),

('my_teaching_schedule', 'Jadwal Mengajar', '/kelas-ampuan/jadwal', 'clock', 'Pengajaran', 51, (SELECT id FROM auth_schema.menus WHERE code='my_classes'), true),
('subject_summaries', 'Rekap Nilai Mapel', '/penilaian/rekap', 'chart-column', 'Penilaian', 53, (SELECT id FROM auth_schema.menus WHERE code='student_grades'), true),

('student_promotions', 'Kenaikan & Kelulusan', '/wali-kelas/kenaikan', 'award', 'Perwalian', 62, (SELECT id FROM auth_schema.menus WHERE code='homeroom_class'), true),

('report_calculation', 'Kalkulasi Rapor', '/rapor/kalkulasi', 'calculator', 'Evaluasi', 71, (SELECT id FROM auth_schema.menus WHERE code='reports'), true),
('report_attendance', 'Input Kehadiran Rapor', '/rapor/kehadiran', 'calendar-check-2', 'Evaluasi', 72, (SELECT id FROM auth_schema.menus WHERE code='reports'), true),
('report_publish', 'Publish Rapor', '/rapor/publish', 'send', 'Evaluasi', 73, (SELECT id FROM auth_schema.menus WHERE code='reports'), true),

('my_schedule', 'Jadwal Pelajaran', '/siswa/jadwal', 'calendar-clock', 'Akademik', 83, (SELECT id FROM auth_schema.menus WHERE code='my_class_info'), true),
('my_attendance', 'Riwayat Kehadiran', '/siswa/kehadiran', 'calendar-check', 'Akademik', 84, (SELECT id FROM auth_schema.menus WHERE code='my_class_info'), true),
('child_attendance', 'Kehadiran Anak', '/wali/kehadiran', 'calendar-check', 'Pemantauan', 92, (SELECT id FROM auth_schema.menus WHERE code='child_progress'), true),
('notifications', 'Notifikasi', '/notifikasi', 'bell', 'Umum', 998, NULL, true)
ON CONFLICT (code) DO UPDATE SET
  label = EXCLUDED.label,
  path = EXCLUDED.path,
  icon = EXCLUDED.icon,
  menu_group = EXCLUDED.menu_group,
  sort_order = EXCLUDED.sort_order,
  parent_id = EXCLUDED.parent_id,
  is_active = EXCLUDED.is_active,
  updated_at = NOW();

-- Make some existing menus children for clearer tree (idempotent)
UPDATE auth_schema.menus SET parent_id = (SELECT id FROM auth_schema.menus WHERE code='class_rooms'), sort_order=40, menu_group='Akademik'
WHERE code IN ('students','teachers');
UPDATE auth_schema.menus SET parent_id = (SELECT id FROM auth_schema.menus WHERE code='ppdb'), sort_order=33 WHERE code='ppdb_registration';
UPDATE auth_schema.menus SET parent_id = (SELECT id FROM auth_schema.menus WHERE code='ppdb'), sort_order=34 WHERE code='ppdb_status';
UPDATE auth_schema.menus SET parent_id = NULL WHERE code IN ('dashboard','account');

-- Align deprecated Lucide icon names to current Lucide v0.4+ names
UPDATE auth_schema.menus SET icon = 'sliders-horizontal' WHERE code = 'grade_components';
UPDATE auth_schema.menus SET icon = 'chart-bar' WHERE code IN ('my_grades', 'child_progress');
UPDATE auth_schema.menus SET icon = 'circle-check' WHERE code = 'ppdb_status';

-- Permission matrix (actionable API/domain permissions)
INSERT INTO auth_schema.permissions (code, name, description) VALUES
('auth.users.read', 'Read Users', 'View users'),
('auth.users.manage', 'Manage Users', 'Create/update/disable users'),
('auth.roles.read', 'Read Roles', 'View roles'),
('auth.roles.manage', 'Manage Roles', 'Assign roles and role menus'),
('auth.permissions.read', 'Read Permissions', 'View permissions'),
('auth.permissions.manage', 'Manage Permissions', 'Assign role permissions'),
('auth.audit.read', 'Read Audit Logs', 'View audit logs'),
('auth.menus.manage', 'Manage Menus', 'Create/update/delete menus'),

('academic.master.read', 'Read Academic Master', 'View academic master data'),
('academic.master.manage', 'Manage Academic Master', 'Manage academic master data'),
('admission.read', 'Read Admissions', 'View PPDB/admissions'),
('admission.manage', 'Manage Admissions', 'Manage PPDB/admissions and decisions'),
('transfer.read', 'Read Transfers', 'View student transfers'),
('transfer.manage', 'Manage Transfers', 'Manage student transfers'),
('teacher_recruitment.read', 'Read Teacher Recruitment', 'View vacancies/applications'),
('teacher_recruitment.manage', 'Manage Teacher Recruitment', 'Manage teacher recruitment'),
('grading.read', 'Read Grades', 'View grades/components'),
('grading.manage', 'Manage Grades', 'Input grades/components'),
('report.read', 'Read Reports', 'View term reports'),
('report.manage', 'Manage Reports', 'Calculate/publish reports'),
('student.self.read', 'Read Own Student Data', 'Student self access'),
('guardian.child.read', 'Read Child Data', 'Guardian child access'),
('ppdb.public.apply', 'Apply PPDB', 'Applicant PPDB access')
ON CONFLICT (code) DO UPDATE SET
  name = EXCLUDED.name,
  description = EXCLUDED.description,
  updated_at = NOW();

-- Rebuild role_permissions baseline for core roles
DELETE FROM auth_schema.role_permissions
WHERE role_id IN (SELECT id FROM auth_schema.roles WHERE code IN ('ADMIN','OPERATOR','TEACHER','HOMEROOM_TEACHER','STUDENT','GUARDIAN','APPLICANT'));

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r CROSS JOIN auth_schema.permissions p WHERE r.code = 'ADMIN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'academic.master.read','academic.master.manage','admission.read','admission.manage','transfer.read','transfer.manage','teacher_recruitment.read','teacher_recruitment.manage','report.read'
) WHERE r.code='OPERATOR' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'academic.master.read','grading.read','grading.manage','report.read'
) WHERE r.code='TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'academic.master.read','grading.read','grading.manage','report.read','report.manage'
) WHERE r.code='HOMEROOM_TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN ('student.self.read','report.read') WHERE r.code='STUDENT' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN ('guardian.child.read','report.read') WHERE r.code='GUARDIAN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN ('ppdb.public.apply') WHERE r.code='APPLICANT' ON CONFLICT DO NOTHING;

-- Rebuild role-menu mapping for core roles
DELETE FROM auth_schema.role_menus
WHERE role_id IN (SELECT id FROM auth_schema.roles WHERE code IN ('ADMIN','OPERATOR','TEACHER','HOMEROOM_TEACHER','STUDENT','GUARDIAN','APPLICANT'));

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','notifications','account','admin_roles','admin_users','admin_permissions','admin_audit_logs','admin_menus','admin_sessions','admin_settings',
  'academic_years','academic_terms','grade_levels','subjects','teaching_assignments',
  'ppdb','ppdb_periods','ppdb_applications','ppdb_documents','ppdb_enrollments',
  'transfers','transfers_requests','transfers_conversions','teacher_recruitment','teacher_vacancies','teacher_applications',
  'class_rooms','class_schedule','class_auto_assign','students','teachers','reports','report_calculation','report_attendance','report_publish'
) WHERE r.code='ADMIN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','notifications','account','academic_years','academic_terms','grade_levels','subjects','teaching_assignments',
  'ppdb','ppdb_periods','ppdb_applications','ppdb_documents','ppdb_enrollments',
  'transfers','transfers_requests','transfers_conversions','teacher_recruitment','teacher_vacancies','teacher_applications',
  'class_rooms','class_schedule','class_auto_assign','students','teachers'
) WHERE r.code='OPERATOR' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','notifications','account','my_classes','my_teaching_schedule','grade_components','student_grades','subject_summaries'
) WHERE r.code='TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','notifications','account','homeroom_class','attendance','student_promotions',
  'reports','report_calculation','report_attendance','report_publish','my_classes','my_teaching_schedule','student_grades','subject_summaries'
) WHERE r.code='HOMEROOM_TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','notifications','account','my_class_info','my_grades','my_reports','my_schedule','my_attendance'
) WHERE r.code='STUDENT' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','notifications','account','child_progress','child_reports','child_attendance'
) WHERE r.code='GUARDIAN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','notifications','account','ppdb','ppdb_registration','ppdb_status'
) WHERE r.code='APPLICANT' ON CONFLICT DO NOTHING;

-- Sample users (DEV ONLY). Password for all: Password123!
WITH creds AS (
  SELECT crypt('Password123!', gen_salt('bf', 10)) AS pwd
)
INSERT INTO auth_schema.users (username, email, phone, password_hash, full_name, is_active, is_verified, must_change_password)
SELECT v.username, v.email, v.phone, c.pwd, v.full_name, true, true, false
FROM creds c
JOIN (VALUES
  ('admin',    'admin@alurdidik.local',    '0800000001', 'Administrator'),
  ('operator', 'operator@alurdidik.local', '0800000002', 'Operator Akademik'),
  ('teacher1', 'teacher1@alurdidik.local', '0800000003', 'Guru Satu'),
  ('wali1',    'wali1@alurdidik.local',    '0800000004', 'Wali Kelas Satu'),
  ('student1', 'student1@alurdidik.local', '0800000005', 'Siswa Satu'),
  ('guardian1','guardian1@alurdidik.local','0800000006', 'Orang Tua Satu'),
  ('applicant1','applicant1@alurdidik.local','0800000007','Pendaftar PPDB Satu')
) AS v(username,email,phone,full_name) ON TRUE
ON CONFLICT (username) DO UPDATE SET
  email = EXCLUDED.email,
  phone = EXCLUDED.phone,
  full_name = EXCLUDED.full_name,
  is_active = true,
  is_verified = true,
  updated_at = NOW();

INSERT INTO auth_schema.user_roles (user_id, role_id)
SELECT u.id, r.id
FROM auth_schema.users u
JOIN auth_schema.roles r ON (
  (u.username='admin' AND r.code='ADMIN') OR
  (u.username='operator' AND r.code='OPERATOR') OR
  (u.username='teacher1' AND r.code='TEACHER') OR
  (u.username='wali1' AND r.code='HOMEROOM_TEACHER') OR
  (u.username='wali1' AND r.code='TEACHER') OR
  (u.username='student1' AND r.code='STUDENT') OR
  (u.username='guardian1' AND r.code='GUARDIAN') OR
  (u.username='applicant1' AND r.code='APPLICANT') OR
  (u.username='guru' AND r.code='TEACHER')
)
ON CONFLICT DO NOTHING;

COMMIT;
