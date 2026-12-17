Secara keseluruhan **schema dan modul `auth` sudah rapi** (tabel di [20240101001_create_auth_schema.sql](file:///Users/ilham/project/personal/AlurDidik/backend/migrations/20240101001_create_auth_schema.sql) lengkap dengan soft-delete, audit logs, password history, session rotation, dan menu tree di `004`–`006`; seluruh SQL sudah dipisah ke `src/queries/auth/`).

Namun masih ada beberapa hal yang **perlu diperhatikan / bisa dilengkapi**:

### 1. Keamanan & Siklus Token
- **Cek sesi aktif di `jwt_auth_middleware`** ([auth_handler.rs](file:///Users/ilham/project/personal/AlurDidik/backend/src/handlers/auth_handler.rs#L710-L714)): Saat ini hanya memverifikasi signature & expiry JWT, belum mengecek `revoked_at` pada `auth_schema.user_sessions` (untuk `claims.sid`). Akibatnya, setelah `logout` atau `DELETE /sessions/{id}`, access token lama masih bisa dipakai sampai expired.
- **Hashing token verifikasi & reset password**: Kolom `token_hash` di `verification_tokens` dan `password_reset_tokens` masih menyimpan raw UUID token secara langsung ([auth_service.rs](file:///Users/ilham/project/personal/AlurDidik/backend/src/services/auth_service.rs#L212-L240)), sebaiknya di-hash (misalnya SHA-256) sebelum disimpan.

### 2. Kelengkapan Fitur Auth & RBAC
- **Manajemen User & Role dari Admin**:
  - Belum ada `POST /api/v1/auth/users` (admin membuat user langsung tanpa flow registrasi publik).
  - Belum ada `DELETE /api/v1/auth/users/{id}/roles/{role_code}` (lepas role dari user) serta CRUD `roles` (`POST/PATCH/DELETE`).
- **Permission-based guard**: Saat ini proteksi masih mengandalkan `require_admin_claims` (`role == "ADMIN"`), belum ada helper/middleware cek `permission` (mis. `auth.users.read`, `admission.manage`) agar role `OPERATOR` atau role custom bisa dibatasi per endpoint (termasuk di `academic_handler.rs`).
- **Pagination konsisten**: Baru `GET /api/v1/auth/users` yang memakai `PaginatedResponse` ([pagination.rs](file:///Users/ilham/project/personal/AlurDidik/backend/src/utils/pagination.rs)); `GET /api/v1/auth/audit-logs` masih memakai `limit` sederhana tanpa metadata `_links` / `totalItems`.

### 3. Kebersihan Kode (Code Hygiene)
- **Duplikasi DTO**: Struct di [auth_dto.rs](file:///Users/ilham/project/personal/AlurDidik/backend/src/dtos/auth_dto.rs) (`UserListQuery`, `AuditLogQuery`, `VerifyAccountRequest`, `ChangePasswordRequest`, `AssignRoleRequest`, dll.) masih didefinisikan ulang di [auth_handler.rs](file:///Users/ilham/project/personal/AlurDidik/backend/src/handlers/auth_handler.rs).
- **Error type `auth_service.rs`**: Beberapa fungsi (`logout_user`, `change_password`, `confirm_password_reset`, `assign_role`, menu CRUD) masih mengembalikan `Result<_, String>` alih-alih `AppError`.

Kalau mau, saya bisa langsung bantu kerjakan poin mana yang ingin diprioritaskan (misalnya cek `revoked_at` sesi di JWT middleware, deduplikasi DTO, atau pagination di `audit-logs`).
