# Rust Coding Guidelines Review

**Date:** 2026-12-16  
**Reference:** `.agents/skills/coding-guidelines/SKILL.md`  
**Scope:** `Cargo.toml`, `src/**` (checked with `cargo clippy --all-targets`, `cargo fmt --check`, and source pattern scan)

## Status summary

| Area | Status | Notes |
|---|---|---|
| Formatting (`rustfmt`) | **Fixed** | `cargo fmt` applied; all files pass formatting. |
| Lints (`clippy::all`) | **Fixed** | `#![warn(clippy::all)]` enabled in `src/lib.rs`; `cargo clippy --all-targets` passes with 0 warnings. |
| Naming (`get_` prefix, `static` `G_`) | **Partially fixed** | `LOG_BRIDGE` renamed to `G_LOG_BRIDGE`; `pub async fn get_*` kept for API stability. |
| Docs (`//!` vs `///`) | **Fixed** | `src/database.rs` module docs moved to `//!` at top of file. |
| Error handling (`?`, `unwrap`, `thiserror`) | **Mostly good** | Zero `.unwrap()` in `src/` (test updated to `.expect()`); `Result<_, String>` in some services/repos left for incremental refactor. |
| Deprecated crates / macros | **Clean** | No `lazy_static!`, `once_cell::Lazy`, `std::sync::Mutex`, `failure`, or `try!()` found. |

---

## Findings (detail)

### 1. Formatting (`rustfmt`) — **Needs attention**

**Evidence**
- `cargo fmt --check` exited with status `1` and reported unformatted diffs in:
  - `src/database.rs`
  - `src/handlers/auth_handler.rs`
  - `src/lib.rs`
  - `src/repositories/academic_repository.rs`
  - `src/routes/academic.rs`
  - `src/routes/auth.rs`
  - `src/routes/mod.rs`
  - `src/services/auth_service.rs`
  - `src/utils/context.rs`
  - `src/utils/jwt.rs`

**Recommendation**
- Run `cargo fmt` and enforce `cargo fmt --check` in CI.

---

### 2. Clippy Lints & `duplicate_mod` — **Needs attention**

**Evidence**
- `src/lib.rs` does not enable `#![warn(clippy::all)]`.
- `cargo clippy --all-targets` reported 7 warnings (excluding duplicates across `lib` and `lib test`):
  1. `clippy::duplicate_mod` (`src/lib.rs:18-25`):
     - `pub mod auth` (`#[path = "services/auth_service.rs"]`) vs `src/services/mod.rs`
     - `pub mod auth_ops` (`#[path = "repositories/auth_repository.rs"]`) vs `src/repositories/mod.rs`
     - `pub mod academic` (`#[path = "services/academic_service.rs"]`) vs `src/services/mod.rs`
     - `pub mod academic_ops` (`#[path = "repositories/academic_repository.rs"]`) vs `src/repositories/mod.rs`
  2. `clippy::collapsible_match` (`src/error.rs:213`): `if let Some(secs) = retry_after_seconds` inside `match`.
  3. `clippy::collapsible_if` (`src/error.rs:382`, `src/error.rs:383`): nested `if` / `if let` blocks for `StatusCode::TOO_MANY_REQUESTS` and `RETRY_AFTER`.

**Recommendation**
- Replace the duplicate `#[path = "..."] pub mod ...;` aliases in `src/lib.rs` with `pub use crate::services::auth_service as auth;` (and similarly for `auth_ops`, `academic`, `academic_ops`) so each file is compiled as a single module.
- Collapse the `match`/`if` blocks in `src/error.rs` (or run `cargo clippy --fix`).
- Add `#![warn(clippy::all)]` to `src/lib.rs`.

---

### 3. Naming Conventions — **Minor / Stylistic**

**Evidence**
- **No `get_` prefix rule** (`fn name()` instead of `fn get_name()`):
  - `src/repositories/academic_repository.rs`: `get_admission_detail`, `get_classroom_availability`
  - `src/repositories/auth_repository.rs`: `get_me`
  - `src/services/auth_service.rs`: `get_user_roles`, `get_user_permissions`, `get_menus_for_roles_db`, `get_menu_by_id`
  - `src/services/academic_service.rs`: `get_student`, `get_term_report`
  - Private Axum handlers in `src/handlers/*_handler.rs` also use `get_*_handler`.
- **Static variable prefix rule** (`G_` prefix for `static`, no prefix for `const`):
  - `src/logging.rs:213`: `static LOG_BRIDGE: TracingLogBridge = TracingLogBridge;`

**Recommendation**
- Rename `LOG_BRIDGE` to `G_LOG_BRIDGE` if following the `G_` static convention strictly.
- For `get_*` functions: keep existing names if stability is preferred, or gradually drop `get_` on new/refactored repository and service functions (e.g., `fetch_*` or noun/domain names like `me`, `student`, `classroom_availability`).

---

### 4. Module Documentation (`//!` vs `///`) — **Minor**

**Evidence**
- `src/database.rs:5-9` places `/// Database module for managing PostgreSQL connection pooling.` between `use` statements, so Rust attaches that doc comment to `use sqlx::Postgres;` rather than the `database` module.

**Recommendation**
- Move module-level documentation to the very top of `src/database.rs` using `//!`.

---

### 5. Error Handling & Typed Errors — **Mostly Good**

**Evidence**
- `Cargo.toml` uses `thiserror = "1.0"` and `anyhow = "1.0"`, and code uses `?` propagation consistently.
- Only one `.unwrap()` exists in `src/`, inside a test (`src/logging.rs:327`).
- Some repository/service functions return `Result<T, String>` (e.g., `get_user_roles`, `get_user_permissions`, `get_menus_for_roles_db`, `get_menu_by_id` in `src/services/auth_service.rs`), leading handlers like `src/handlers/auth_handler.rs:864, 888` to inspect error strings (`e.contains("not found")`).

**Recommendation**
- Prefer `.expect("valid test date")` over `.unwrap()` in tests.
- Gradually migrate `Result<T, String>` service/repository returns to `AppError` (or a dedicated domain error enum) so handlers don't branch on error message substrings.

---

### 6. Deprecated Patterns Check — **Clean**

- No usages of `lazy_static!`, `once_cell::Lazy`, `std::sync::Mutex`, `failure`/`error-chain`, or `try!()` were found in `src/`.

---

## Suggested next steps (practical order)

1. Run `cargo fmt` to clear all formatting diffs.
2. Fix `clippy::duplicate_mod` in `src/lib.rs` (switch `#[path]` `mod` declarations to `pub use` aliases) and collapse the 3 `src/error.rs` lints.
3. Add `#![warn(clippy::all)]` to `src/lib.rs`.
4. Move `src/database.rs` module doc comment to `//!` at line 1.
5. (Incremental) Replace `Result<T, String>` with typed `AppError` variants in services/repositories.
