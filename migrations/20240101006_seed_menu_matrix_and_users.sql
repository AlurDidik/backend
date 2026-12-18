-- UNIFIED SEED: roles, top-level menus, submenus (Lucide icons), role-permission matrix, and sample dev users
-- Safe to re-run (idempotent upserts; rebuilds role_menus/role_permissions for listed roles).
BEGIN;

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- 1. Base roles (idempotent)
INSERT INTO auth_schema.roles (code, name, description) VALUES
('ADMIN', 'Administrator', 'Full system access'),
('OPERATOR', 'Academic Operator', 'Academic operations and admissions'),
('TEACHER', 'Teacher', 'Teaching and grading'),
('HOMEROOM_TEACHER', 'Homeroom Teacher', 'Homeroom, attendance, and reports'),
('STUDENT', 'Student', 'Student self-service'),
('GUARDIAN', 'Guardian / Parent', 'Guardian monitoring'),
('APPLICANT', 'PPDB Applicant', 'PPDB applicant access')
ON CONFLICT (code) DO UPDATE SET
  name = EXCLUDED.name,
  description = EXCLUDED.description,
  updated_at = NOW();

-- 2. Top-level menus (all icons verified against Lucide)
INSERT INTO auth_schema.menus (code, label, path, icon, menu_group, sort_order, parent_id, is_active)
VALUES
('dashboard', 'Dashboard', '/dashboard', 'layout-dashboard', 'Umum', 1, NULL, true),
('admin_roles', 'Kelola Role', '/admin/roles', 'shield', 'Administrasi', 10, NULL, true),
('academic_years', 'Tahun Ajaran & Periode', '/akademik/tahun-ajaran', 'calendar', 'Akademik', 20, NULL, true),
('ppdb', 'Penerimaan Siswa (PPDB)', '/ppdb', 'user-plus', 'Penerimaan', 30, NULL, true),
('transfers', 'Siswa Pindahan (Mutasi)', '/mutasi', 'arrow-left-right', 'Penerimaan', 31, NULL, true),
('teacher_recruitment', 'Rekrutmen Guru', '/rekrutmen-guru', 'briefcase', 'Kepegawaian', 32, NULL, true),
('class_rooms', 'Rombongan Belajar', '/kelas', 'school', 'Akademik', 40, NULL, true),
('my_classes', 'Kelas Ampuan', '/kelas-ampuan', 'book-open', 'Pengajaran', 50, NULL, true),
('grade_components', 'Komponen Penilaian', '/penilaian/komponen', 'sliders-horizontal', 'Penilaian', 51, NULL, true),
('student_grades', 'Input Nilai Siswa', '/penilaian/nilai', 'clipboard-check', 'Penilaian', 52, NULL, true),
('homeroom_class', 'Kelas Perwalian', '/wali-kelas', 'users', 'Perwalian', 60, NULL, true),
('attendance', 'Rekap Absensi', '/wali-kelas/absensi', 'calendar-check', 'Perwalian', 61, NULL, true),
('reports', 'Rapor & Kelulusan', '/rapor', 'file-text', 'Evaluasi', 70, NULL, true),
('my_class_info', 'Kelas & Pengajar', '/siswa/kelas', 'school', 'Akademik', 80, NULL, true),
('my_grades', 'Progres Nilai', '/siswa/nilai', 'chart-bar', 'Akademik', 81, NULL, true),
('my_reports', 'Rapor Digital', '/siswa/rapor', 'file-text', 'Akademik', 82, NULL, true),
('child_progress', 'Progres Belajar Anak', '/wali/progres', 'chart-bar', 'Pemantauan', 90, NULL, true),
('child_reports', 'Rapor Anak', '/wali/rapor', 'file-text', 'Pemantauan', 91, NULL, true),
('notifications', 'Notifikasi', '/notifikasi', 'bell', 'Umum', 998, NULL, true),
('account', 'Pengaturan Akun', '/akun', 'user-cog', 'Umum', 999, NULL, true)
ON CONFLICT (code) DO UPDATE SET
  label = EXCLUDED.label,
  path = EXCLUDED.path,
  icon = EXCLUDED.icon,
  menu_group = EXCLUDED.menu_group,
  sort_order = EXCLUDED.sort_order,
  parent_id = EXCLUDED.parent_id,
  is_active = EXCLUDED.is_active,
  updated_at = NOW();

-- 3. Submenus (parent_id resolved from top-level menus above)
INSERT INTO auth_schema.menus (code, label, path, icon, menu_group, sort_order, parent_id, is_active)
VALUES
('dashboard_overview', 'Ringkasan', '/dashboard/ringkasan', 'activity', 'Umum', 2, (SELECT id FROM auth_schema.menus WHERE code='dashboard'), true),
('dashboard_announcements', 'Pengumuman', '/dashboard/pengumuman', 'megaphone', 'Umum', 3, (SELECT id FROM auth_schema.menus WHERE code='dashboard'), true),

('admin_users', 'Manajemen User', '/admin/users', 'users', 'Administrasi', 11, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_permissions', 'Matrix Permission', '/admin/permissions', 'key-round', 'Administrasi', 12, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_audit_logs', 'Audit Log', '/admin/audit-logs', 'scroll-text', 'Administrasi', 13, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_menus', 'Manajemen Menu', '/admin/menus', 'list-tree', 'Administrasi', 14, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_sessions', 'Sesi Aktif', '/admin/sessions', 'monitor-smartphone', 'Administrasi', 15, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),
('admin_settings', 'Pengaturan Sistem', '/admin/settings', 'settings', 'Administrasi', 16, (SELECT id FROM auth_schema.menus WHERE code='admin_roles'), true),

('academic_terms', 'Tahun Ajaran & Term', '/akademik/term', 'calendar-days', 'Akademik', 21, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),
('grade_levels', 'Tingkat / Jenjang Kelas', '/akademik/jenjang', 'layers', 'Akademik', 22, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),
('subjects', 'Mata Pelajaran', '/akademik/mapel', 'book-copy', 'Akademik', 23, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),
('teaching_assignments', 'Penugasan Mengajar', '/akademik/penugasan', 'clipboard-list', 'Akademik', 24, (SELECT id FROM auth_schema.menus WHERE code='academic_years'), true),

('ppdb_periods', 'Periode & Kuota PPDB', '/ppdb/periode', 'calendar-range', 'Penerimaan', 30, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_applications', 'Daftar Pendaftar', '/ppdb/pendaftar', 'file-input', 'Penerimaan', 31, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_documents', 'Verifikasi Dokumen', '/ppdb/dokumen', 'file-check-2', 'Penerimaan', 32, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_enrollments', 'Daftar Ulang & Penempatan', '/ppdb/daftar-ulang', 'user-check', 'Penerimaan', 33, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_registration', 'Pendaftaran PPDB', '/ppdb/daftar', 'user-plus', 'PPDB', 34, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),
('ppdb_status', 'Status Seleksi PPDB', '/ppdb/status', 'circle-check', 'PPDB', 35, (SELECT id FROM auth_schema.menus WHERE code='ppdb'), true),

('transfers_requests', 'Pengajuan Mutasi', '/mutasi/pengajuan', 'arrow-right-left', 'Penerimaan', 34, (SELECT id FROM auth_schema.menus WHERE code='transfers'), true),
('transfers_conversions', 'Konversi Nilai Mutasi', '/mutasi/konversi', 'file-diff', 'Penerimaan', 35, (SELECT id FROM auth_schema.menus WHERE code='transfers'), true),
('teacher_vacancies', 'Lowongan Guru', '/rekrutmen-guru/lowongan', 'megaphone', 'Kepegawaian', 36, (SELECT id FROM auth_schema.menus WHERE code='teacher_recruitment'), true),
('teacher_applications', 'Lamaran Guru', '/rekrutmen-guru/lamaran', 'inbox', 'Kepegawaian', 37, (SELECT id FROM auth_schema.menus WHERE code='teacher_recruitment'), true),

('students', 'Data Siswa', '/kelas/siswa', 'users', 'Akademik', 41, (SELECT id FROM auth_schema.menus WHERE code='class_rooms'), true),
('teachers', 'Data Guru', '/kelas/guru', 'graduation-cap', 'Akademik', 42, (SELECT id FROM auth_schema.menus WHERE code='class_rooms'), true),
('class_schedule', 'Jadwal & Kapasitas Kelas', '/kelas/kapasitas', 'layout-grid', 'Akademik', 43, (SELECT id FROM auth_schema.menus WHERE code='class_rooms'), true),
('class_auto_assign', 'Penempatan Kelas Otomatis', '/kelas/penempatan', 'wand-sparkles', 'Akademik', 44, (SELECT id FROM auth_schema.menus WHERE code='class_rooms'), true),

('my_teaching_schedule', 'Jadwal Mengajar', '/kelas-ampuan/jadwal', 'clock', 'Pengajaran', 51, (SELECT id FROM auth_schema.menus WHERE code='my_classes'), true),
('grade_components_weights', 'Bobot Penilaian', '/penilaian/komponen/bobot', 'scale', 'Penilaian', 52, (SELECT id FROM auth_schema.menus WHERE code='grade_components'), true),
('grade_components_rubrics', 'Rubrik & KKM', '/penilaian/komponen/rubrik', 'list-checks', 'Penilaian', 53, (SELECT id FROM auth_schema.menus WHERE code='grade_components'), true),
('subject_summaries', 'Rekap Nilai Mapel', '/penilaian/nilai/rekap', 'chart-column', 'Penilaian', 54, (SELECT id FROM auth_schema.menus WHERE code='student_grades'), true),

('student_promotions', 'Kenaikan & Kelulusan', '/wali-kelas/kenaikan', 'award', 'Perwalian', 62, (SELECT id FROM auth_schema.menus WHERE code='homeroom_class'), true),
('attendance_daily', 'Input Absensi Harian', '/wali-kelas/absensi/harian', 'calendar-plus', 'Perwalian', 63, (SELECT id FROM auth_schema.menus WHERE code='attendance'), true),
('attendance_recap', 'Rekap Ketidakhadiran', '/wali-kelas/absensi/rekap', 'clipboard-list', 'Perwalian', 64, (SELECT id FROM auth_schema.menus WHERE code='attendance'), true),

('report_calculation', 'Kalkulasi Rapor', '/rapor/kalkulasi', 'calculator', 'Evaluasi', 71, (SELECT id FROM auth_schema.menus WHERE code='reports'), true),
('report_attendance', 'Input Kehadiran Rapor', '/rapor/kehadiran', 'calendar-check-2', 'Evaluasi', 72, (SELECT id FROM auth_schema.menus WHERE code='reports'), true),
('report_publish', 'Publish Rapor', '/rapor/publish', 'send', 'Evaluasi', 73, (SELECT id FROM auth_schema.menus WHERE code='reports'), true),

('my_schedule', 'Jadwal Pelajaran', '/siswa/kelas/jadwal', 'calendar-clock', 'Akademik', 83, (SELECT id FROM auth_schema.menus WHERE code='my_class_info'), true),
('my_attendance', 'Riwayat Kehadiran', '/siswa/kelas/kehadiran', 'calendar-check', 'Akademik', 84, (SELECT id FROM auth_schema.menus WHERE code='my_class_info'), true),
('my_grades_assignments', 'Nilai Tugas & Ujian', '/siswa/nilai/tugas', 'file-spreadsheet', 'Akademik', 85, (SELECT id FROM auth_schema.menus WHERE code='my_grades'), true),
('my_grades_transcript', 'Rekap Nilai Semester', '/siswa/nilai/rekap', 'award', 'Akademik', 86, (SELECT id FROM auth_schema.menus WHERE code='my_grades'), true),
('my_reports_history', 'Arsip Rapor', '/siswa/rapor/arsip', 'archive', 'Akademik', 87, (SELECT id FROM auth_schema.menus WHERE code='my_reports'), true),
('my_reports_download', 'Unduh Rapor PDF', '/siswa/rapor/unduh', 'download', 'Akademik', 88, (SELECT id FROM auth_schema.menus WHERE code='my_reports'), true),

('child_attendance', 'Kehadiran Anak', '/wali/progres/kehadiran', 'calendar-check', 'Pemantauan', 92, (SELECT id FROM auth_schema.menus WHERE code='child_progress'), true),
('child_reports_summary', 'Ringkasan Capaian', '/wali/rapor/ringkasan', 'chart-line', 'Pemantauan', 93, (SELECT id FROM auth_schema.menus WHERE code='child_reports'), true),
('child_reports_download', 'Unduh Rapor Anak', '/wali/rapor/unduh', 'download', 'Pemantauan', 94, (SELECT id FROM auth_schema.menus WHERE code='child_reports'), true),

('notifications_unread', 'Belum Dibaca', '/notifikasi/belum-dibaca', 'bell-dot', 'Umum', 998, (SELECT id FROM auth_schema.menus WHERE code='notifications'), true),
('notifications_preferences', 'Preferensi Notifikasi', '/notifikasi/preferensi', 'sliders-horizontal', 'Umum', 999, (SELECT id FROM auth_schema.menus WHERE code='notifications'), true),
('account_profile', 'Profil Saya', '/akun/profil', 'user', 'Umum', 1000, (SELECT id FROM auth_schema.menus WHERE code='account'), true),
('account_security', 'Keamanan & Password', '/akun/keamanan', 'lock', 'Umum', 1001, (SELECT id FROM auth_schema.menus WHERE code='account'), true)
ON CONFLICT (code) DO UPDATE SET
  label = EXCLUDED.label,
  path = EXCLUDED.path,
  icon = EXCLUDED.icon,
  menu_group = EXCLUDED.menu_group,
  sort_order = EXCLUDED.sort_order,
  parent_id = EXCLUDED.parent_id,
  is_active = EXCLUDED.is_active,
  updated_at = NOW();

-- 4. Permission matrix (actionable API/domain permissions)
INSERT INTO auth_schema.permissions (code, name, description) VALUES
('dashboard.read', 'Read Dashboard', 'View dashboard overview and summary'),
('announcement.read', 'Read Announcements', 'View school announcements'),
('announcement.manage', 'Manage Announcements', 'Create/update/publish announcements'),

('auth.users.read', 'Read Users', 'View users'),
('auth.users.manage', 'Manage Users', 'Create/update/disable users'),
('auth.roles.read', 'Read Roles', 'View roles'),
('auth.roles.manage', 'Manage Roles', 'Assign roles and role menus'),
('auth.permissions.read', 'Read Permissions', 'View permissions'),
('auth.permissions.manage', 'Manage Permissions', 'Assign role permissions'),
('auth.audit.read', 'Read Audit Logs', 'View audit logs'),
('auth.menus.read', 'Read Menus', 'View navigation menus and tree'),
('auth.menus.manage', 'Manage Menus', 'Create/update/delete menus'),
('auth.sessions.read', 'Read Sessions', 'View active user sessions'),
('auth.sessions.revoke', 'Revoke Sessions', 'Revoke active user sessions'),

('academic.master.read', 'Read Academic Master', 'View academic master data'),
('academic.master.manage', 'Manage Academic Master', 'Manage academic master data'),
('teaching_assignment.read', 'Read Teaching Assignments', 'View teacher-subject-class assignments'),
('teaching_assignment.manage', 'Manage Teaching Assignments', 'Assign teachers to classes and subjects'),
('student.read', 'Read Students', 'View student directory and profiles'),
('student.manage', 'Manage Students', 'Create/update/manage students'),
('teacher.read', 'Read Teachers', 'View teacher directory and profiles'),
('teacher.manage', 'Manage Teachers', 'Create/update/manage teachers'),
('class.read', 'Read Classes', 'View classrooms and enrollments'),
('class.manage', 'Manage Classes', 'Create/update/manage classrooms'),
('class.auto_assign', 'Auto-Assign Classes', 'Run automatic classroom placement'),
('attendance.read', 'Read Attendance', 'View attendance records'),
('attendance.manage', 'Manage Attendance', 'Record and update attendance'),
('schedule.read', 'Read Schedules', 'View class schedules'),
('schedule.manage', 'Manage Schedules', 'Create/update/manage class schedules'),
('promotion.read', 'Read Promotions', 'View student promotion and graduation status'),
('promotion.manage', 'Manage Promotions', 'Process student promotion and graduation'),

('admission.read', 'Read Admissions', 'View PPDB/admissions'),
('admission.manage', 'Manage Admissions', 'Manage PPDB/admissions and decisions'),
('admission.document.verify', 'Verify Admission Documents', 'Verify or reject PPDB applicant documents'),
('admission.enroll', 'Enroll Admitted Students', 'Process PPDB re-registration and class placement'),
('transfer.read', 'Read Transfers', 'View student transfers'),
('transfer.manage', 'Manage Transfers', 'Manage student transfers'),
('teacher_recruitment.read', 'Read Teacher Recruitment', 'View vacancies/applications'),
('teacher_recruitment.manage', 'Manage Teacher Recruitment', 'Manage teacher recruitment'),

('grading.read', 'Read Grades', 'View grades/components'),
('grading.manage', 'Manage Grades', 'Input grades/components'),
('grading.component.manage', 'Manage Grade Components', 'Configure grade weights, rubrics, and KKM'),
('report.read', 'Read Reports', 'View term reports'),
('report.manage', 'Manage Reports', 'Calculate and prepare term reports'),
('report.publish', 'Publish Reports', 'Publish finalized term reports'),
('report.download', 'Download Reports', 'Download published report PDFs'),

('notification.read', 'Read Notifications', 'View notifications'),
('notification.manage', 'Manage Notifications', 'Manage notification preferences and status'),
('account.read', 'Read Own Account', 'View own profile and security settings'),
('account.manage', 'Manage Own Account', 'Update own profile and password'),
('system.settings.read', 'Read System Settings', 'View application-wide settings'),
('system.settings.manage', 'Manage System Settings', 'Manage application-wide settings'),
('student.self.read', 'Read Own Student Data', 'Student self access'),
('guardian.child.read', 'Read Child Data', 'Guardian child access'),
('ppdb.public.apply', 'Apply PPDB', 'Applicant PPDB access'),
('ppdb.public.status', 'Check PPDB Status', 'Check public/applicant PPDB selection status')
ON CONFLICT (code) DO UPDATE SET
  name = EXCLUDED.name,
  description = EXCLUDED.description,
  updated_at = NOW();

-- 5. Rebuild role_permissions baseline for core roles
DELETE FROM auth_schema.role_permissions
WHERE role_id IN (SELECT id FROM auth_schema.roles WHERE code IN ('ADMIN','OPERATOR','TEACHER','HOMEROOM_TEACHER','STUDENT','GUARDIAN','APPLICANT'));

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r CROSS JOIN auth_schema.permissions p WHERE r.code = 'ADMIN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'dashboard.read','announcement.read','announcement.manage',
  'academic.master.read','academic.master.manage',
  'teaching_assignment.read','teaching_assignment.manage',
  'student.read','student.manage','teacher.read','teacher.manage',
  'class.read','class.manage','class.auto_assign',
  'attendance.read','attendance.manage','schedule.read','schedule.manage','promotion.read',
  'admission.read','admission.manage','admission.document.verify','admission.enroll',
  'transfer.read','transfer.manage',
  'teacher_recruitment.read','teacher_recruitment.manage','report.read',
  'notification.read','notification.manage','account.read','account.manage'
) WHERE r.code='OPERATOR' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'dashboard.read','announcement.read',
  'academic.master.read','teaching_assignment.read','student.read','class.read',
  'attendance.read','attendance.manage','schedule.read',
  'grading.read','grading.manage','grading.component.manage',
  'report.read','notification.read','notification.manage','account.read','account.manage'
) WHERE r.code='TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'dashboard.read','announcement.read',
  'academic.master.read','teaching_assignment.read','student.read','class.read','class.manage',
  'attendance.read','attendance.manage','schedule.read','promotion.read','promotion.manage',
  'grading.read','grading.manage','report.read','report.manage','report.publish','report.download',
  'notification.read','notification.manage','account.read','account.manage'
) WHERE r.code='HOMEROOM_TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'dashboard.read','announcement.read',
  'student.self.read','schedule.read','attendance.read','report.read','report.download',
  'notification.read','notification.manage','account.read','account.manage'
) WHERE r.code='STUDENT' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'dashboard.read','announcement.read',
  'guardian.child.read','schedule.read','attendance.read','report.read','report.download',
  'notification.read','notification.manage','account.read','account.manage'
) WHERE r.code='GUARDIAN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM auth_schema.roles r JOIN auth_schema.permissions p ON p.code IN (
  'dashboard.read','announcement.read',
  'ppdb.public.apply','ppdb.public.status','notification.read','notification.manage','account.read','account.manage'
) WHERE r.code='APPLICANT' ON CONFLICT DO NOTHING;

-- 6. Rebuild role-menu mapping for core roles
DELETE FROM auth_schema.role_menus
WHERE role_id IN (SELECT id FROM auth_schema.roles WHERE code IN ('ADMIN','OPERATOR','TEACHER','HOMEROOM_TEACHER','STUDENT','GUARDIAN','APPLICANT'));

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','dashboard_overview','dashboard_announcements',
  'notifications','notifications_unread','notifications_preferences',
  'account','account_profile','account_security',
  'admin_roles','admin_users','admin_permissions','admin_audit_logs','admin_menus','admin_sessions','admin_settings',
  'academic_years','academic_terms','grade_levels','subjects','teaching_assignments',
  'ppdb','ppdb_periods','ppdb_applications','ppdb_documents','ppdb_enrollments',
  'transfers','transfers_requests','transfers_conversions','teacher_recruitment','teacher_vacancies','teacher_applications',
  'class_rooms','class_schedule','class_auto_assign','students','teachers','reports','report_calculation','report_attendance','report_publish'
) WHERE r.code='ADMIN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','dashboard_overview','dashboard_announcements',
  'notifications','notifications_unread','notifications_preferences',
  'account','account_profile','account_security',
  'academic_years','academic_terms','grade_levels','subjects','teaching_assignments',
  'ppdb','ppdb_periods','ppdb_applications','ppdb_documents','ppdb_enrollments',
  'transfers','transfers_requests','transfers_conversions','teacher_recruitment','teacher_vacancies','teacher_applications',
  'class_rooms','class_schedule','class_auto_assign','students','teachers'
) WHERE r.code='OPERATOR' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','dashboard_overview','dashboard_announcements',
  'notifications','notifications_unread','notifications_preferences',
  'account','account_profile','account_security',
  'my_classes','my_teaching_schedule','grade_components','grade_components_weights','grade_components_rubrics','student_grades','subject_summaries'
) WHERE r.code='TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','dashboard_overview','dashboard_announcements',
  'notifications','notifications_unread','notifications_preferences',
  'account','account_profile','account_security',
  'homeroom_class','attendance','attendance_daily','attendance_recap','student_promotions',
  'reports','report_calculation','report_attendance','report_publish','my_classes','my_teaching_schedule','student_grades','subject_summaries'
) WHERE r.code='HOMEROOM_TEACHER' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','dashboard_overview','dashboard_announcements',
  'notifications','notifications_unread','notifications_preferences',
  'account','account_profile','account_security',
  'my_class_info','my_schedule','my_attendance',
  'my_grades','my_grades_assignments','my_grades_transcript',
  'my_reports','my_reports_history','my_reports_download'
) WHERE r.code='STUDENT' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','dashboard_overview','dashboard_announcements',
  'notifications','notifications_unread','notifications_preferences',
  'account','account_profile','account_security',
  'child_progress','child_attendance',
  'child_reports','child_reports_summary','child_reports_download'
) WHERE r.code='GUARDIAN' ON CONFLICT DO NOTHING;

INSERT INTO auth_schema.role_menus(role_id, menu_id)
SELECT r.id, m.id FROM auth_schema.roles r JOIN auth_schema.menus m ON m.code IN (
  'dashboard','dashboard_overview','dashboard_announcements',
  'notifications','notifications_unread','notifications_preferences',
  'account','account_profile','account_security',
  'ppdb','ppdb_registration','ppdb_status'
) WHERE r.code='APPLICANT' ON CONFLICT DO NOTHING;

-- 7. Sample users (DEV ONLY — do not run in production). Password for all: Password123!
WITH creds AS (
  SELECT crypt('Password123!', gen_salt('bf', 10)) AS pwd
)
INSERT INTO auth_schema.users (username, email, phone, password_hash, full_name, is_active, is_verified, must_change_password)
SELECT v.username, v.email, v.phone, c.pwd, v.full_name, true, true, true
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
  password_hash = EXCLUDED.password_hash,
  full_name = EXCLUDED.full_name,
  is_active = true,
  is_verified = true,
  must_change_password = true,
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
  (u.username='applicant1' AND r.code='APPLICANT')
)
ON CONFLICT DO NOTHING;

COMMIT;
