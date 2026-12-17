Cara paling praktis di project ini: pakai Swagger UI (sudah jadi satu halaman, per-section).
1) Buka Swagger (untuk lihat & maintenance data)
1. Jalankan backend:
cargo run
2. Buka:
-
-
3. Login dulu (section Auth - Session → POST /api/v1/auth/login):
{
  "identifier": "admin",
  "password": "Password123!"
}
(akun dev seed; ganti jika di environment lain)
4. Copy access_token, klik Authorize di Swagger, isi:
Bearer <access_token>
5. Setelah itu bisa panggil endpoint GET (lihat list) dan POST/PATCH/PUT/DELETE (maintenance).
2) Endpoint untuk lihat list data (umum dipakai)
Auth / User / RBAC
- GET /api/v1/auth/users — list user
- GET /api/v1/auth/roles — list role
- GET /api/v1/auth/permissions — list permission
- GET /api/v1/auth/roles/{id}/permissions (assign) / lihat via role-permission matrix di DB/docs
- GET /api/v1/auth/menus/all — list semua menu (admin)
- GET /api/v1/auth/menus/tree — list menu bentuk tree (parent/submenu)
- GET /api/v1/auth/audit-logs — list audit log
- GET /api/v1/auth/sessions — list session user yang sedang login
Academic (master & operasional)
- GET /api/v1/academic/academic-years
- GET /api/v1/academic/academic-terms?academic_year_id=...
- GET /api/v1/academic/grade-levels
- GET /api/v1/academic/subjects
- GET /api/v1/academic/class-rooms?academic_year_id=...
- GET /api/v1/academic/teachers
- GET /api/v1/academic/teaching-assignments?academic_year_id=...
- GET /api/v1/academic/admissions?academic_year_id=...&status=...
- GET /api/v1/academic/admission-periods?academic_year_id=...
- GET /api/v1/academic/transfers?academic_year_id=...&status=...
- GET /api/v1/academic/teacher-vacancies?academic_year_id=...&status=...
- GET /api/v1/academic/teacher-applications?vacancy_id=...&status=...
3) Endpoint untuk maintenance data (contoh)
- Menu: POST /api/v1/auth/menus (create/upsert), PATCH /api/v1/auth/menus/{id}, DELETE /api/v1/auth/menus/{id}, POST /api/v1/auth/roles/menus (assign menu ke role)
- User/RBAC: PATCH /api/v1/auth/users/{id}/status, DELETE /api/v1/auth/users/{id} (soft delete), POST /api/v1/auth/roles/assign, POST /api/v1/auth/roles/{id}/permissions
- Academic master: POST /api/v1/academic/academic-years, /academic-terms, /grade-levels, /subjects, /class-rooms, /teachers, /teaching-assignments
- Proses akademik: endpoint decision/verify/calculate/publish (lihat section Academic - Admissions (PPDB), Transfers, Grading & Reports di Swagger)
Catatan: tidak semua entity punya CRUD lengkap (tergantung endpoint yang sudah tersedia). Gunakan Swagger sebagai referensi endpoint yang aktif.
4) Kalau mau cek langsung via database (opsional/dev)
Contoh (PostgreSQL):
select id, username, email, is_active, is_verified from auth_schema.users order by id;
select id, code, label, parent_id, path, is_active from auth_schema.menus order by sort_order, id;
select r.code as role, p.code as permission
from auth_schema.role_permissions rp
join auth_schema.roles r on r.id = rp.role_id
join auth_schema.permissions p on p.id = rp.permission_id
order by r.code, p.code;
Untuk mapping akses/menu yang sudah disiapkan, lihat juga: docs/rbac-menu-matrix.md.
