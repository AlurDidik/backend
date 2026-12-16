# Neki Review (Readiness / Compatibility)

**Date:** 2026-12-16  
**Scope:** `Cargo.toml`, `src/database.rs`, `src/main.rs`, `src/auth*.rs`, `src/academic*.rs`, `migrations/*`  
**Context:** Current config targets local Postgres (`.env.example`: `postgresql://...localhost:5432/alurdidik`). This is a **Neki-readiness** review (not a report from a running Neki cluster).

## Status update (after fixes)

| Finding | Status | Notes |
|---|---|---|
| 1. App-startup DDL | **Mitigated (code)** | Runtime startup no longer runs schema DDL by default. Legacy bootstrap is opt-in via `DB_RUN_SCHEMA_MIGRATIONS=true`. Migrations remain in `migrations/` as the source for schema changes. |
| 2. Sequence-heavy IDs | **Open (schema decision)** | Still uses `BIGSERIAL`/`SMALLSERIAL` for most tables. Requires ID strategy decision/migration (`uuidv7`/Snowflake-style) before sharding/high-write scale. |
| 3. No shard/tenant key | **Open (schema/product decision)** | No tenant/shard key or uniqueness/FK redesign yet. Required before sharding. |
| 4. Transaction single-shard discipline | **Partially mitigated** | Optional Neki session guards added (`DB_NEKI_TX_MODE`, `DB_NEKI_FANOUT`) via env. `auto_assign_classes` now reads/writes inside the same transaction. Query/transaction scoping by shard key still pending (depends on #3). |
| 5. Scatter-prone query shapes | **Open** | Optional filter/list/batch patterns remain. Needs shard-key predicates + `EXPLAIN (NEKI_PLAN)` gating when targeting Neki. |
| 6. Connection settings not Neki-ready | **Fixed (config/code)** | `.env.example` includes Neki DSN with `sslmode=verify-full` and no PgBouncer port. Pool timeouts/limits are configurable. |
| Hygiene: `auto_assign_classes` tx consistency | **Fixed** | Classroom availability is read inside the same tx executor. |

## Summary

The codebase is a clean single-Postgres design today, but it is **not fully Neki/shard-ready** yet. Startup/connection risks called out in the original review were mitigated in code; schema-level sharding readiness (ID strategy, shard key, uniqueness/FK co-location, scatter control) still requires design decisions.

- If the target is **"run on Neki unsharded first"**: (1) and (6) are addressed in code/config. Unsharded Neki supports the current `BIGSERIAL`/FK schema as standard Postgres; validate with a real Neki connection, `gen_random_uuid()` availability, and an out-of-band migration workflow.
- If the target is **"shard later"**: address **(2)-(5)** in schema/query design before data grows.

---

## Findings (detail)

### 1. App-startup DDL is a poor fit for Neki (and risky in general) — **Mitigated**

**Evidence (original)**
- `src/database.rs` ran schema creation/migration on every boot (`CREATE SCHEMA/TABLE/INDEX IF NOT EXISTS`, `ALTER TABLE ... ADD COLUMN IF NOT EXISTS`, trigger/function DDL). `src/main.rs` called this during startup.
- SQL migrations also exist under `migrations/` while DDL was also embedded in code (two sources of truth / drift risk).

**Fix applied**
- `src/database.rs` now initializes pool only by default.
- Legacy DDL bootstrap runs only when `DB_RUN_SCHEMA_MIGRATIONS=true` (explicit opt-in for local/bootstrap scenarios).
- `.env.example` defaults `DB_RUN_SCHEMA_MIGRATIONS=false`.

**Remaining recommendation**
- Move fully to out-of-band migrations. On Neki, use managed DDL workflows (Online/Direct DDL) instead of app-time/native DDL.
- Keep runtime startup to connection/pool initialization only (no schema mutation).

### 2. ID strategy is sequence-heavy (not shard-ready for hot/write-scaled tables) — **Open**

**Evidence**
- Most tables use `BIGSERIAL`/`SMALLSERIAL` PKs (`migrations/*`, `src/database.rs`).
- Only `auth_schema.user_sessions.id` uses UUID (`DEFAULT gen_random_uuid()`).

**Why it matters on Neki**
- Sequences can become hot/bottlenecked and require placement care. Changing placement does not copy current value.

**Recommendation**
- For tables that may shard or have high write rates, prefer globally unique, index-friendly IDs such as `uuidv7()` (or app-generated Snowflake-style IDs).
- Keep shard key leading in composite primary keys for child tables.
- For retained sequence/identity columns, plan `CACHE` and placement consciously.

### 3. Schema is not sharding-ready (no shard/tenant key) — **Open**

**Evidence**
- Domain tables use independent surrogate IDs; no common tenant/shard key carried through child tables and queries.
- Global single-column uniques (`username`, `email`, `registration_number`, `nisn`, `certificate_number`, etc.).
- Many FKs span `auth_schema` / `academic_schema` and related business tables.

**Why it matters on Neki**
- Uniqueness/FK/routing/co-location/transaction guarantees depend on shard-key design.

**Recommendation**
- Decide single-tenant-forever vs shardable.
- If shardable, pick a stable shard key, add it to tenant-scoped tables, lead composite PK/indexes with it, and scope uniqueness/FKs accordingly.

### 4. Transactions need single-shard discipline on Neki — **Partially mitigated**

**Evidence**
- Multi-statement transactions exist (`assign_role_permissions`, `create_admission`, `enroll_student`, `transition_admission`, `decide_teacher_application`, `auto_assign_classes`, `rollover_academic_year`).

**Fix applied**
- Optional per-connection Neki guards (env-controlled): `DB_NEKI_TX_MODE` (`single|multi`) and `DB_NEKI_FANOUT` (`off|single|multi`).
- `auto_assign_classes` now reads classroom availability using the same transaction executor (`&mut *tx`) as subsequent writes.

**Remaining recommendation**
- Model each business transaction to a single shard-key value (after #3); on Neki, multi-shard reads do not share a snapshot and multi-shard writes are not atomic in Platform Preview.
- Note that `after_connect` sets `__neki.tx_mode` and `__neki.fanout` once at connection time without `SHOW` verification. In dev/CI on Neki, also confirm `__neki.*` settings before `BEGIN` via `SHOW` (Neki silently accepts misspelled `__neki.*` GUCs as custom parameters that do nothing).

### 5. Query shapes likely to fan out / scatter when sharded — **Open**

**Evidence**
- Optional filters like `WHERE ($1::BIGINT IS NULL OR academic_year_id = $1)` and batch jobs over broad datasets.

**Recommendation**
- Require shard-key predicates on hot paths.
- Inspect with `EXPLAIN (NEKI_PLAN, COSTS OFF, FORMAT TEXT)` and gate with `__neki.fanout`.
- Treat cross-dataset batch jobs as controlled/offline workflows.

### 6. Connection settings are not Neki-ready — **Fixed**

**Evidence (original)**
- `sqlx::Pool::connect(database_url)` used defaults; `.env.example` had no TLS parameters.

**Fix applied**
- `src/database.rs` uses `PgPoolOptions` with configurable `DB_MAX_CONNECTIONS`, `DB_ACQUIRE_TIMEOUT_SECS`, `DB_IDLE_TIMEOUT_SECS` (+ connect options setup). Note: `DB_CONNECT_TIMEOUT_SECS` is parsed for deploy/docs compatibility but currently unused (`PgConnectOptions` does not enforce it).
- `.env.example` includes Neki DSN example: `...?sslmode=verify-full` and notes "no PgBouncer/6432 pooler port".
- Optional Neki session guard env vars documented (`DB_NEKI_TX_MODE`, `DB_NEKI_FANOUT`), with allowlist validation and warning logs on invalid values.

**Recommendation**
- Use real Neki credentials/host and keep `sslmode=verify-full`.
- Tune pool size for app + Neki-side pooling.

## Lower / hygiene notes

1. **`gen_random_uuid()` / extensions** — still used for session IDs; confirm extension availability on Neki target.
2. **`auto_assign_classes` tx/executor consistency** — **fixed** (same tx executor used for reads/writes).
3. **No Neki routing/observability hooks** — partially addressed by optional session guards; still no `EXPLAIN (NEKI_PLAN)`/`NK013` handling in app code.
4. **`DB_CONNECT_TIMEOUT_SECS` placeholder** — parsed in `src/database.rs` but currently unused.

## Suggested next steps (practical order)

1. Validate deployment on Neki **unsharded** with out-of-band migrations (e.g., `sqlx-cli` or Neki Online/Direct DDL) and no runtime DDL.
2. Define target: unsharded-only vs shard-ready.
3. If shard-ready, choose shard key + ID strategy (`uuidv7`/composite keys) and redesign PK/unique/FK/indexes.
4. Add plan checks (`EXPLAIN (NEKI_PLAN)`) and CI guards for `__neki.tx_mode`/`__neki.fanout`.
5. Add `NK013`/Neki-specific error observability where relevant.
