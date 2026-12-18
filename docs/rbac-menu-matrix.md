# RBAC, Menu & Submenu Matrix (AlurDidik)

This document maps the current seeded **roles**, **permissions**, **menus/submenus**, and **sample users** in `auth_schema`.

> Source of truth (seed): `migrations/20240101006_seed_menu_matrix_and_users.sql`  
> Submenu support migration: `migrations/20240101005_menu_submenus_and_crud.sql`  
> Unified API docs: `/docs` (Swagger) / `/api-docs/openapi.json`

## 1) Roles

| Code | Name | Description |
|---|---|---|
| `ADMIN` | Administrator | Full system access and IAM management |
| `OPERATOR` | Academic Operator | Manages PPDB, admissions, and academic records |
| `TEACHER` | Teacher | Subject teacher with grading access |
| `HOMEROOM_TEACHER` | Homeroom Teacher | Manages class reports and student promotion decisions |
| `STUDENT` | Student | Student portal access |
| `GUARDIAN` | Guardian / Parent | Parent/guardian portal access |
| `APPLICANT` | PPDB Applicant | Prospective student registering through PPDB |

## 2) Menu / Submenu Structure

Legend:
- **Top-level menu** = no parent
- **Submenu** = indented under its parent

| Menu Group | Menu / Submenu (code) | Path | Lucide Icon | Parent |
|---|---|---|---|---|
| Administrasi | `admin_roles` (Kelola Role) | `/admin/roles` | `shield` | - |
| Administrasi | ↳ `admin_users` (Manajemen User) | `/admin/users` | `users` | `admin_roles` |
| Administrasi | ↳ `admin_permissions` (Matrix Permission) | `/admin/permissions` | `key-round` | `admin_roles` |
| Administrasi | ↳ `admin_audit_logs` (Audit Log) | `/admin/audit-logs` | `scroll-text` | `admin_roles` |
| Administrasi | ↳ `admin_menus` (Manajemen Menu) | `/admin/menus` | `list-tree` | `admin_roles` |
| Administrasi | ↳ `admin_sessions` (Sesi Aktif) | `/admin/sessions` | `monitor-smartphone` | `admin_roles` |
| Administrasi | ↳ `admin_settings` (Pengaturan Sistem) | `/admin/settings` | `settings` | `admin_roles` |
| Akademik | `academic_years` (Tahun Ajaran & Periode) | `/akademik/tahun-ajaran` | `calendar` | - |
| Akademik | ↳ `academic_terms` (Tahun Ajaran & Term) | `/akademik/term` | `calendar-days` | `academic_years` |
| Akademik | ↳ `grade_levels` (Tingkat / Jenjang Kelas) | `/akademik/jenjang` | `layers` | `academic_years` |
| Akademik | ↳ `subjects` (Mata Pelajaran) | `/akademik/mapel` | `book-copy` | `academic_years` |
| Akademik | ↳ `teaching_assignments` (Penugasan Mengajar) | `/akademik/penugasan` | `clipboard-list` | `academic_years` |
| Akademik | `class_rooms` (Rombongan Belajar) | `/kelas` | `school` | - |
| Akademik | ↳ `students` (Data Siswa) | `/kelas/siswa` | `users` | `class_rooms` |
| Akademik | ↳ `teachers` (Data Guru) | `/kelas/guru` | `graduation-cap` | `class_rooms` |
| Akademik | ↳ `class_schedule` (Jadwal & Kapasitas Kelas) | `/kelas/kapasitas` | `layout-grid` | `class_rooms` |
| Akademik | ↳ `class_auto_assign` (Penempatan Kelas Otomatis) | `/kelas/penempatan` | `wand-sparkles` | `class_rooms` |
| Akademik | `my_class_info` (Kelas & Pengajar) | `/siswa/kelas` | `school` | - |
| Akademik | ↳ `my_schedule` (Jadwal Pelajaran) | `/siswa/kelas/jadwal` | `calendar-clock` | `my_class_info` |
| Akademik | ↳ `my_attendance` (Riwayat Kehadiran) | `/siswa/kelas/kehadiran` | `calendar-check` | `my_class_info` |
| Akademik | `my_grades` (Progres Nilai) | `/siswa/nilai` | `chart-bar` | - |
| Akademik | ↳ `my_grades_assignments` (Nilai Tugas & Ujian) | `/siswa/nilai/tugas` | `file-spreadsheet` | `my_grades` |
| Akademik | ↳ `my_grades_transcript` (Rekap Nilai Semester) | `/siswa/nilai/rekap` | `award` | `my_grades` |
| Akademik | `my_reports` (Rapor Digital) | `/siswa/rapor` | `file-text` | - |
| Akademik | ↳ `my_reports_history` (Arsip Rapor) | `/siswa/rapor/arsip` | `archive` | `my_reports` |
| Akademik | ↳ `my_reports_download` (Unduh Rapor PDF) | `/siswa/rapor/unduh` | `download` | `my_reports` |
| Evaluasi | `reports` (Rapor & Kelulusan) | `/rapor` | `file-text` | - |
| Evaluasi | ↳ `report_calculation` (Kalkulasi Rapor) | `/rapor/kalkulasi` | `calculator` | `reports` |
| Evaluasi | ↳ `report_attendance` (Input Kehadiran Rapor) | `/rapor/kehadiran` | `calendar-check-2` | `reports` |
| Evaluasi | ↳ `report_publish` (Publish Rapor) | `/rapor/publish` | `send` | `reports` |
| Kepegawaian | `teacher_recruitment` (Rekrutmen Guru) | `/rekrutmen-guru` | `briefcase` | - |
| Kepegawaian | ↳ `teacher_vacancies` (Lowongan Guru) | `/rekrutmen-guru/lowongan` | `megaphone` | `teacher_recruitment` |
| Kepegawaian | ↳ `teacher_applications` (Lamaran Guru) | `/rekrutmen-guru/lamaran` | `inbox` | `teacher_recruitment` |
| PPDB | ↳ `ppdb_registration` (Pendaftaran PPDB) | `/ppdb/daftar` | `user-plus` | `ppdb` |
| PPDB | ↳ `ppdb_status` (Status Seleksi PPDB) | `/ppdb/status` | `circle-check` | `ppdb` |
| Pemantauan | `child_progress` (Progres Belajar Anak) | `/wali/progres` | `chart-bar` | - |
| Pemantauan | ↳ `child_attendance` (Kehadiran Anak) | `/wali/progres/kehadiran` | `calendar-check` | `child_progress` |
| Pemantauan | `child_reports` (Rapor Anak) | `/wali/rapor` | `file-text` | - |
| Pemantauan | ↳ `child_reports_summary` (Ringkasan Capaian) | `/wali/rapor/ringkasan` | `chart-line` | `child_reports` |
| Pemantauan | ↳ `child_reports_download` (Unduh Rapor Anak) | `/wali/rapor/unduh` | `download` | `child_reports` |
| Penerimaan | `ppdb` (Penerimaan Siswa (PPDB)) | `/ppdb` | `user-plus` | - |
| Penerimaan | ↳ `ppdb_periods` (Periode & Kuota PPDB) | `/ppdb/periode` | `calendar-range` | `ppdb` |
| Penerimaan | ↳ `ppdb_applications` (Daftar Pendaftar) | `/ppdb/pendaftar` | `file-input` | `ppdb` |
| Penerimaan | ↳ `ppdb_documents` (Verifikasi Dokumen) | `/ppdb/dokumen` | `file-check-2` | `ppdb` |
| Penerimaan | ↳ `ppdb_enrollments` (Daftar Ulang & Penempatan) | `/ppdb/daftar-ulang` | `user-check` | `ppdb` |
| Penerimaan | `transfers` (Siswa Pindahan (Mutasi)) | `/mutasi` | `arrow-left-right` | - |
| Penerimaan | ↳ `transfers_requests` (Pengajuan Mutasi) | `/mutasi/pengajuan` | `arrow-right-left` | `transfers` |
| Penerimaan | ↳ `transfers_conversions` (Konversi Nilai Mutasi) | `/mutasi/konversi` | `file-diff` | `transfers` |
| Pengajaran | `my_classes` (Kelas Ampuan) | `/kelas-ampuan` | `book-open` | - |
| Pengajaran | ↳ `my_teaching_schedule` (Jadwal Mengajar) | `/kelas-ampuan/jadwal` | `clock` | `my_classes` |
| Penilaian | `grade_components` (Komponen Penilaian) | `/penilaian/komponen` | `sliders-horizontal` | - |
| Penilaian | ↳ `grade_components_weights` (Bobot Penilaian) | `/penilaian/komponen/bobot` | `scale` | `grade_components` |
| Penilaian | ↳ `grade_components_rubrics` (Rubrik & KKM) | `/penilaian/komponen/rubrik` | `list-checks` | `grade_components` |
| Penilaian | `student_grades` (Input Nilai Siswa) | `/penilaian/nilai` | `clipboard-check` | - |
| Penilaian | ↳ `subject_summaries` (Rekap Nilai Mapel) | `/penilaian/nilai/rekap` | `chart-column` | `student_grades` |
| Perwalian | `homeroom_class` (Kelas Perwalian) | `/wali-kelas` | `users` | - |
| Perwalian | ↳ `student_promotions` (Kenaikan & Kelulusan) | `/wali-kelas/kenaikan` | `award` | `homeroom_class` |
| Perwalian | `attendance` (Rekap Absensi) | `/wali-kelas/absensi` | `calendar-check` | - |
| Perwalian | ↳ `attendance_daily` (Input Absensi Harian) | `/wali-kelas/absensi/harian` | `calendar-plus` | `attendance` |
| Perwalian | ↳ `attendance_recap` (Rekap Ketidakhadiran) | `/wali-kelas/absensi/rekap` | `clipboard-list` | `attendance` |
| Umum | `dashboard` (Dashboard) | `/dashboard` | `layout-dashboard` | - |
| Umum | ↳ `dashboard_overview` (Ringkasan) | `/dashboard/ringkasan` | `activity` | `dashboard` |
| Umum | ↳ `dashboard_announcements` (Pengumuman) | `/dashboard/pengumuman` | `megaphone` | `dashboard` |
| Umum | `notifications` (Notifikasi) | `/notifikasi` | `bell` | - |
| Umum | ↳ `notifications_unread` (Belum Dibaca) | `/notifikasi/belum-dibaca` | `bell-dot` | `notifications` |
| Umum | ↳ `notifications_preferences` (Preferensi Notifikasi) | `/notifikasi/preferensi` | `sliders-horizontal` | `notifications` |
| Umum | `account` (Pengaturan Akun) | `/akun` | `user-cog` | - |
| Umum | ↳ `account_profile` (Profil Saya) | `/akun/profil` | `user` | `account` |
| Umum | ↳ `account_security` (Keamanan & Password) | `/akun/keamanan` | `lock` | `account` |

## 3) Role -> Menu Access Matrix

`Y` = role has menu access (via `auth_schema.role_menus`)

| Menu Code | ADMIN | OPERATOR | TEACHER | HOMEROOM_TEACHER | STUDENT | GUARDIAN | APPLICANT |
|---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| `dashboard` | Y | Y | Y | Y | Y | Y | Y |
| `dashboard_overview` | Y | Y | Y | Y | Y | Y | Y |
| `dashboard_announcements` | Y | Y | Y | Y | Y | Y | Y |
| `notifications` | Y | Y | Y | Y | Y | Y | Y |
| `notifications_unread` | Y | Y | Y | Y | Y | Y | Y |
| `notifications_preferences` | Y | Y | Y | Y | Y | Y | Y |
| `account` | Y | Y | Y | Y | Y | Y | Y |
| `account_profile` | Y | Y | Y | Y | Y | Y | Y |
| `account_security` | Y | Y | Y | Y | Y | Y | Y |
| `admin_roles` | Y | - | - | - | - | - | - |
| `admin_users` | Y | - | - | - | - | - | - |
| `admin_permissions` | Y | - | - | - | - | - | - |
| `admin_audit_logs` | Y | - | - | - | - | - | - |
| `admin_menus` | Y | - | - | - | - | - | - |
| `admin_sessions` | Y | - | - | - | - | - | - |
| `admin_settings` | Y | - | - | - | - | - | - |
| `academic_years` | Y | Y | - | - | - | - | - |
| `academic_terms` | Y | Y | - | - | - | - | - |
| `grade_levels` | Y | Y | - | - | - | - | - |
| `subjects` | Y | Y | - | - | - | - | - |
| `teaching_assignments` | Y | Y | - | - | - | - | - |
| `class_rooms` | Y | Y | - | - | - | - | - |
| `students` | Y | Y | - | - | - | - | - |
| `teachers` | Y | Y | - | - | - | - | - |
| `class_schedule` | Y | Y | - | - | - | - | - |
| `class_auto_assign` | Y | Y | - | - | - | - | - |
| `ppdb` | Y | Y | - | - | - | - | Y |
| `ppdb_periods` | Y | Y | - | - | - | - | - |
| `ppdb_applications` | Y | Y | - | - | - | - | - |
| `ppdb_documents` | Y | Y | - | - | - | - | - |
| `ppdb_enrollments` | Y | Y | - | - | - | - | - |
| `ppdb_registration` | - | - | - | - | - | - | Y |
| `ppdb_status` | - | - | - | - | - | - | Y |
| `transfers` | Y | Y | - | - | - | - | - |
| `transfers_requests` | Y | Y | - | - | - | - | - |
| `transfers_conversions` | Y | Y | - | - | - | - | - |
| `teacher_recruitment` | Y | Y | - | - | - | - | - |
| `teacher_vacancies` | Y | Y | - | - | - | - | - |
| `teacher_applications` | Y | Y | - | - | - | - | - |
| `my_classes` | - | - | Y | Y | - | - | - |
| `my_teaching_schedule` | - | - | Y | Y | - | - | - |
| `grade_components` | - | - | Y | - | - | - | - |
| `grade_components_weights` | - | - | Y | - | - | - | - |
| `grade_components_rubrics` | - | - | Y | - | - | - | - |
| `student_grades` | - | - | Y | Y | - | - | - |
| `subject_summaries` | - | - | Y | Y | - | - | - |
| `homeroom_class` | - | - | - | Y | - | - | - |
| `attendance` | - | - | - | Y | - | - | - |
| `attendance_daily` | - | - | - | Y | - | - | - |
| `attendance_recap` | - | - | - | Y | - | - | - |
| `student_promotions` | - | - | - | Y | - | - | - |
| `reports` | Y | - | - | Y | - | - | - |
| `report_calculation` | Y | - | - | Y | - | - | - |
| `report_attendance` | Y | - | - | Y | - | - | - |
| `report_publish` | Y | - | - | Y | - | - | - |
| `my_class_info` | - | - | - | - | Y | - | - |
| `my_grades` | - | - | - | - | Y | - | - |
| `my_grades_assignments` | - | - | - | - | Y | - | - |
| `my_grades_transcript` | - | - | - | - | Y | - | - |
| `my_reports` | - | - | - | - | Y | - | - |
| `my_reports_history` | - | - | - | - | Y | - | - |
| `my_reports_download` | - | - | - | - | Y | - | - |
| `my_schedule` | - | - | - | - | Y | - | - |
| `my_attendance` | - | - | - | - | Y | - | - |
| `child_progress` | - | - | - | - | - | Y | - |
| `child_reports` | - | - | - | - | - | Y | - |
| `child_reports_summary` | - | - | - | - | - | Y | - |
| `child_reports_download` | - | - | - | - | - | Y | - |
| `child_attendance` | - | - | - | - | - | Y | - |

## 4) Permission Matrix (Optimized Baseline)

`Y` = role has permission (via `auth_schema.role_permissions`)

| Permission Code | ADMIN | OPERATOR | TEACHER | HOMEROOM_TEACHER | STUDENT | GUARDIAN | APPLICANT |
|---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| `academic.master.manage` | Y | Y | - | - | - | - | - |
| `academic.master.read` | Y | Y | Y | Y | - | - | - |
| `account.manage` | Y | Y | Y | Y | Y | Y | Y |
| `account.read` | Y | Y | Y | Y | Y | Y | Y |
| `admission.document.verify` | Y | Y | - | - | - | - | - |
| `admission.enroll` | Y | Y | - | - | - | - | - |
| `admission.manage` | Y | Y | - | - | - | - | - |
| `admission.read` | Y | Y | - | - | - | - | - |
| `announcement.manage` | Y | Y | - | - | - | - | - |
| `announcement.read` | Y | Y | Y | Y | Y | Y | Y |
| `attendance.manage` | Y | Y | Y | Y | - | - | - |
| `attendance.read` | Y | Y | Y | Y | Y | Y | - |
| `auth.audit.read` | Y | - | - | - | - | - | - |
| `auth.menus.manage` | Y | - | - | - | - | - | - |
| `auth.menus.read` | Y | - | - | - | - | - | - |
| `auth.permissions.manage` | Y | - | - | - | - | - | - |
| `auth.permissions.read` | Y | - | - | - | - | - | - |
| `auth.roles.manage` | Y | - | - | - | - | - | - |
| `auth.roles.read` | Y | - | - | - | - | - | - |
| `auth.sessions.read` | Y | - | - | - | - | - | - |
| `auth.sessions.revoke` | Y | - | - | - | - | - | - |
| `auth.users.manage` | Y | - | - | - | - | - | - |
| `auth.users.read` | Y | - | - | - | - | - | - |
| `class.auto_assign` | Y | Y | - | - | - | - | - |
| `class.manage` | Y | Y | - | Y | - | - | - |
| `class.read` | Y | Y | Y | Y | - | - | - |
| `dashboard.read` | Y | Y | Y | Y | Y | Y | Y |
| `grading.component.manage` | Y | - | Y | - | - | - | - |
| `grading.manage` | Y | - | Y | Y | - | - | - |
| `grading.read` | Y | - | Y | Y | - | - | - |
| `guardian.child.read` | Y | - | - | - | - | Y | - |
| `notification.manage` | Y | Y | Y | Y | Y | Y | Y |
| `notification.read` | Y | Y | Y | Y | Y | Y | Y |
| `ppdb.public.apply` | Y | - | - | - | - | - | Y |
| `ppdb.public.status` | Y | - | - | - | - | - | Y |
| `promotion.manage` | Y | - | - | Y | - | - | - |
| `promotion.read` | Y | Y | - | Y | - | - | - |
| `report.download` | Y | - | - | Y | Y | Y | - |
| `report.manage` | Y | - | - | Y | - | - | - |
| `report.publish` | Y | - | - | Y | - | - | - |
| `report.read` | Y | Y | Y | Y | Y | Y | - |
| `schedule.manage` | Y | Y | - | - | - | - | - |
| `schedule.read` | Y | Y | Y | Y | Y | Y | - |
| `student.manage` | Y | Y | - | - | - | - | - |
| `student.read` | Y | Y | Y | Y | - | - | - |
| `student.self.read` | Y | - | - | - | Y | - | - |
| `system.settings.manage` | Y | - | - | - | - | - | - |
| `system.settings.read` | Y | - | - | - | - | - | - |
| `teacher.manage` | Y | Y | - | - | - | - | - |
| `teacher.read` | Y | Y | - | - | - | - | - |
| `teacher_recruitment.manage` | Y | Y | - | - | - | - | - |
| `teacher_recruitment.read` | Y | Y | - | - | - | - | - |
| `teaching_assignment.manage` | Y | Y | - | - | - | - | - |
| `teaching_assignment.read` | Y | Y | Y | Y | - | - | - |
| `transfer.manage` | Y | Y | - | - | - | - | - |
| `transfer.read` | Y | Y | - | - | - | - | - |

## 5) Sample Users (DEV Seed)

All seeded users below use password: `Password123!` (`must_change_password = true`, development only — do not run in production).

| Username | Full Name | Roles | Intended Use |
|---|---|---|---|
| `admin` | Administrator | `ADMIN` | Full admin / IAM / all modules |
| `operator` | Operator Akademik | `OPERATOR` | PPDB, transfers, recruitment, master data ops |
| `teacher1` | Guru Satu | `TEACHER` | Teaching, grading input |
| `wali1` | Wali Kelas Satu | `HOMEROOM_TEACHER`, `TEACHER` | Homeroom + teaching/grading/report publish |
| `student1` | Siswa Satu | `STUDENT` | Student self-service menus |
| `guardian1` | Orang Tua Satu | `GUARDIAN` | Guardian monitoring menus |
| `applicant1` | Pendaftar PPDB Satu | `APPLICANT` | PPDB registration/status |

## 6) Notes / Maintenance

- This is a **menu visibility + permission baseline**. Endpoint-level authorization may still need explicit checks depending on handler implementation.
- Re-apply/update seed:
  - `migrations/20240101005_menu_submenus_and_crud.sql` (submenu column)
  - `migrations/20240101006_seed_menu_matrix_and_users.sql` (menu/permission/user seed)
- If frontend consumes `/api/v1/auth/menus` or `/api/v1/auth/menus/tree`, the submenu structure is available via `parent_id`.
