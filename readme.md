# AlurDidik Backend

Rust backend service for **AlurDidik**, built with `tokio`, `sqlx` (PostgreSQL), `bcrypt`, `serde`, and `tracing`. It uses a multi-schema PostgreSQL architecture separating identity/authentication (`auth_schema`) from academic operations (`academic_schema`).

## Project Structure

```text
backend/
├── Cargo.toml
├── migrations/
│   ├── 20240101001_create_auth_schema.sql
│   └── 20240101002_create_academic_schema.sql
└── src/
    ├── main.rs       # Entry point, env/tracing setup, pool initialization, service re-exports
    ├── database.rs   # PostgreSQL pool initialization and idempotent schema migrations
    ├── auth.rs       # Authentication, session management, password change & history
    └── academic.rs   # PPDB admissions, student enrollment, student details, term reports
```

## Database Architecture

The database is organized into two PostgreSQL schemas (created idempotently on startup via `database::run_schema_migrations`, and also provided as SQL files in `migrations/`):

### `auth_schema` (Identity & Access Management)
- `users`: User accounts, verification/active flags, login attempt tracking, and lockouts.
- `roles` & `user_roles`: Role definitions and user-to-role assignments.
- `user_sessions`: UUID-based refresh token sessions with IP address, device info, expiry, and revocation.
- `password_histories`: Historical password hashes with change reason (`INITIAL_SETUP`, `USER_CHANGE`, `FORGOT_PASSWORD`, `ADMIN_RESET`).
- `password_reset_tokens`: Expiring reset tokens across `EMAIL`, `WHATSAPP`, and `SMS` channels.
- `auth_audit_logs`: Security event audit trail with `INET` and `JSONB` metadata.

### `academic_schema` (Academic Operations)
- `academic_years` & `academic_terms`: Academic calendar supporting `SEMESTER` and `CATURWULAN` term systems.
- `admissions`: PPDB applicant records (`ZONASI`, `PRESTASI`, `AFIRMASI`, `PERPINDAHAN`, `REGULER`), twin/sibling grouping, and `JSONB` criteria scores.
- `students` & `teachers`: Student and teacher profiles linked to `auth_schema.users`.
- `grade_levels`, `class_rooms`, `subjects`, `teaching_assignments`: Classrooms, homeroom teachers, subjects, and minimum passing grades.
- `student_class_enrollments`: Student placement per academic year (`AUTO_CRITERIA`, `MANUAL`, `PROMOTION`, `RETENTION`).
- `grade_components`, `student_grades`, `subject_term_summaries`, `student_term_reports`: Weighted grading, attendance, rankings, promotion/graduation decisions, and report publishing.

## Services Overview

All service functions accept a shared `&Pool<Postgres>` connection pool:

- **`auth` (`src/auth.rs`)**
  - `login(pool, identifier, password, ip_address)`
  - `refresh_session(pool, refresh_token, ip_address)`
  - `logout_user(pool, user_id)`
  - `change_password(pool, user_id, current_password, new_password)`
  - `is_password_in_history(pool, user_id, plain_password)`
- **`academic` (`src/academic.rs`)**
  - `create_admission(pool, data, applicant_user_id)`
  - `enroll_student(pool, data)`
  - `get_student(pool, student_id)`
  - `publish_term_report(pool, report_id, published, decided_by_teacher_id)`
  - `get_term_report(pool, student_id, academic_term_id)`

## API Routes & Swagger UI

The HTTP server (`axum`) keeps Auth, Academic, and PPDB Public routes separated by path, and exposes a single unified Swagger UI that groups them by section/tag:

- **Unified Swagger UI**: `http://localhost:8080/docs`
- **Unified OpenAPI JSON**: `http://localhost:8080/api-docs/openapi.json`
- **Groups (tags/sections)**: `Auth`, `Academic`, `PPDB Public`

### Auth API (`/api/v1/auth`, tag: `Auth`)
  - `POST /api/v1/auth/login`
  - `POST /api/v1/auth/refresh`
  - `POST /api/v1/auth/logout`
  - `POST /api/v1/auth/change-password`
  - (plus the rest of the auth endpoints shown in Swagger)

### Academic API (`/api/v1/academic`, tag: `Academic`)
  - `POST /api/v1/academic/admissions`
  - `POST /api/v1/academic/enrollments`
  - `GET /api/v1/academic/students/{id}`
  - `PUT /api/v1/academic/reports/{report_id}/publish`
  - `GET /api/v1/academic/students/{student_id}/reports/{academic_term_id}`
  - (plus the rest of the academic endpoints shown in Swagger)

### PPDB Public API (`/api/v1/public/ppdb`, tag: `PPDB Public`, no auth required, per-IP rate limited)
  - Rate limit: default `30` requests / `60` seconds per client IP (`429 Too Many Requests` with `Retry-After` header, `retry_after_seconds`, and localized try-again message; `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset` on allowed responses)
  - `GET /api/v1/public/ppdb/academic-years`
  - `GET /api/v1/public/ppdb/grade-levels`
  - `GET /api/v1/public/ppdb/periods`
  - `GET /api/v1/public/ppdb/periods/{id}/quotas`
  - `POST /api/v1/public/ppdb/admissions`
  - `POST /api/v1/public/ppdb/admissions/{id}/documents`
  - `POST /api/v1/public/ppdb/registrations/{registration_number}/documents`
  - `GET /api/v1/public/ppdb/status?registration_number=PPDB-XXXX`

## Setup & Running

### Prerequisites
- Rust toolchain (Edition 2024)
- PostgreSQL database

### Environment Variables
Create a `.env` file in `backend/` (or export in your shell):

```env
DATABASE_URL=postgresql://postgres:password@localhost:5432/alurdidik

# Optional database bootstrap & mock data (set true for local/dev only)
DB_RUN_SCHEMA_MIGRATIONS=false
DB_ENABLE_MOCK_DATA=false

# Optional rate limiting
# Per-IP API rate limit (defaults: 120 requests / 60s; Swagger UI /docs is excluded)
RATE_LIMIT_MAX_REQUESTS=120
RATE_LIMIT_REFILL_SECS=60
# Per-IP rate limit for /api/v1/public/ppdb/* (defaults: 30 requests / 60s)
PPDB_RATE_LIMIT_MAX_REQUESTS=30
PPDB_RATE_LIMIT_WINDOW_SECS=60

# Optional logging configuration (saved under <LOG_DIR>/<APP_NAME>/YYYY/MM/YYYY-MM-DD.log)
LOG_DIR=logs
APP_NAME=alurdidik
# Or set a full custom root path (overrides LOG_DIR and APP_NAME):
# LOG_PATH=/var/log/alurdidik
RUST_LOG=info,backend=debug,sqlx=warn
```

### Database Migrations (Without Docker)

#### 1. First-Time Setup
1. Ensure PostgreSQL is running locally and create the database (and role if needed):
   ```bash
   # Create role 'postgres' if it does not exist yet (e.g. Homebrew PostgreSQL on macOS)
   psql postgres -c "CREATE ROLE postgres WITH SUPERUSER LOGIN PASSWORD 'password';"

   # Create the database
   createdb -U postgres alurdidik
   ```
   *(Alternatively, use your existing macOS/local PostgreSQL role in `DATABASE_URL` inside `.env`.)*

2. Apply the initial schemas (`auth_schema` and `academic_schema`) using **one** of these methods:
   - **Automatic on startup (built-in)**:
     ```bash
     cargo run
     ```
     `database::init_pool` calls `database::run_schema_migrations` on startup, creating both schemas, tables, indexes, triggers, and seed roles idempotently.
   - **Manual via `psql`**:
     ```bash
     psql "$DATABASE_URL" -f migrations/20240101001_create_auth_schema.sql
     psql "$DATABASE_URL" -f migrations/20240101002_create_academic_schema.sql
     ```
   - **Using `sqlx-cli`** (optional):
     ```bash
     cargo install sqlx-cli --no-default-features --features postgres
     sqlx migrate run
     ```
     *(Note: `sqlx-cli` uses the integer before the first `_` as the migration version, so keep filenames formatted as `<YYYYMMDDNNN>_<description>.sql` without an extra `_` inside the version.)*

#### 2. Updating Migrations
- **Adding new tables/indexes**: `database::run_schema_migrations` in `src/database.rs` uses `CREATE TABLE IF NOT EXISTS` and `CREATE INDEX IF NOT EXISTS`, so restarting `cargo run` applies new tables/indexes safely.
- **Altering existing tables/columns**: `CREATE TABLE IF NOT EXISTS` does not modify existing tables. Create a new sequential SQL file in `migrations/` (e.g. `migrations/20240102_003_add_column.sql`) with `ALTER TABLE ... ADD COLUMN IF NOT EXISTS ...`, apply it with `psql "$DATABASE_URL" -f migrations/<file>.sql` (or `sqlx migrate run`), and keep `src/database.rs` in sync.

### Build & Test

```bash
# Type-check and compile
cargo check --tests

# Run unit tests
cargo test

# Run database integration tests (requires DATABASE_URL and running PostgreSQL)
cargo test -- --ignored

# Run the application
cargo run
```

### Run with Docker Compose (PostgreSQL + Backend)

```bash
# Build and start both PostgreSQL and backend
docker compose up -d --build

# Or start only PostgreSQL (to run backend locally with `cargo run`)
docker compose up -d db

# View backend logs
docker compose logs -f backend

# Stop services
docker compose down
```
