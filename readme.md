# AlurDidik Backend

Rust backend service for **AlurDidik**, built with `tokio`, `sqlx` (PostgreSQL), `bcrypt`, `serde`, and `tracing`. It uses a multi-schema PostgreSQL architecture separating identity/authentication (`auth_schema`) from academic operations (`academic_schema`).

## Project Structure

```text
backend/
├── Cargo.toml
├── migrations/
│   ├── 20240101_001_create_auth_schema.sql
│   └── 20240101_002_create_academic_schema.sql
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

The HTTP server (`axum`) separates Auth and Academic routes and mounts an independent OpenAPI spec + Swagger UI for each:

- **Auth API** (`/api/v1/auth`)
  - Swagger UI: `http://localhost:8080/api/v1/auth/docs`
  - OpenAPI JSON: `http://localhost:8080/api/v1/auth/openapi.json`
  - `POST /api/v1/auth/login`
  - `POST /api/v1/auth/refresh`
  - `POST /api/v1/auth/logout`
  - `POST /api/v1/auth/change-password`
- **Academic API** (`/api/v1/academic`)
  - Swagger UI: `http://localhost:8080/api/v1/academic/docs`
  - OpenAPI JSON: `http://localhost:8080/api/v1/academic/openapi.json`
  - `POST /api/v1/academic/admissions`
  - `POST /api/v1/academic/enrollments`
  - `GET /api/v1/academic/students/{id}`
  - `PUT /api/v1/academic/reports/{report_id}/publish`
  - `GET /api/v1/academic/students/{student_id}/reports/{academic_term_id}`

## Setup & Running

### Prerequisites
- Rust toolchain (Edition 2024)
- PostgreSQL database

### Environment Variables
Create a `.env` file in `backend/` (or export in your shell):

```env
DATABASE_URL=postgresql://postgres:password@localhost:5432/alurdidik

# Optional logging configuration (saved under <LOG_DIR>/<APP_NAME>/YYYY/MM/YYYY-MM-DD.log)
LOG_DIR=logs
APP_NAME=alurdidik
# Or set a full custom root path (overrides LOG_DIR and APP_NAME):
# LOG_PATH=/var/log/alurdidik
RUST_LOG=info,backend=debug,sqlx=warn
```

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
