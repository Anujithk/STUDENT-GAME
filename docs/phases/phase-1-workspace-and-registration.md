# Phase 1: Rust Workspace, PostgreSQL & Student Registration

**Status:** Completed

## Objectives
- Establish a modular 4-crate Cargo workspace in pure Rust.
- Connect Axum to PostgreSQL via SQLx with versioned migrations.
- Implement student registration and returning-student access without email, password, Firebase, or OTP authentication.

## Implemented Components

### 1. Cargo Workspace (`Cargo.toml`)
- `crates/shared` (`sba-shared`): Shared validation rules, DTOs, arena geometry, combat rules, and WebSocket protocol types compiling for native and `wasm32-unknown-unknown`.
- `crates/server` (`sba-server`): Axum + Tokio + SQLx HTTP/WebSocket backend and static SPA server.
- `crates/web` (`sba-web`): Leptos CSR WebAssembly frontend styled with Tailwind CSS (`Trunk`).
- `crates/game` (`sba-game`): Bevy 0.20 3D WebAssembly & native client.

### 2. PostgreSQL Schema (`crates/server/migrations/202611280001_init.sql`)
- `branches`: UUID PK, unique `code`, `name`, `is_active`, timestamps; seeded with `CSE`, `ECE`, `EEE`, `ME`, `CE`, `IT`, `AIDS`.
- `semesters`: UUID PK, unique `code` (`S1`–`S8`), `label`, `sort_order`, `is_active`.
- `students`: UUID PK, `full_name`, unique 10-digit `phone_number`, `semester_code` FK, `branch_id` FK, `account_status` (`ACTIVE`/`BLOCKED`), cumulative combat stats, timestamps, and score indexes.
- `game_sessions`: UUID PK, `student_id` FK, SHA-256 `token_hash` unique constraint, `expires_at`, `revoked_at`.
- `admin_users`, `admin_sessions`, `admin_audit_logs`: Separate Argon2id-backed admin security tables.

### 3. Validation & Session Security
- `crates/shared/src/validation.rs`:
  - `validate_full_name`: 2–80 characters, trimmed, alphabetic/spaces/periods/apostrophes/hyphens.
  - `validate_indian_phone`: Strict 10-digit Indian mobile number starting with `6`–`9`.
  - `validate_semester_code`: `S1` through `S8`.
  - `mask_phone`: Masks phone numbers (`******3210`) before exposing profile/admin records.
- `crates/server/src/auth.rs`:
  - Generates 32-byte OS-random tokens, stores SHA-256 hashes in PostgreSQL, issues `HttpOnly`, `SameSite=Lax` cookies (`sba_session`), and supports expiry and logout revocation.

### 4. API Endpoints (`crates/server/src/routes/students.rs`)
- `GET /api/health`
- `GET /api/meta/options`
- `POST /api/students/register`
- `POST /api/students/access`
- `POST /api/students/logout`

## Verification
- Unit tests in `sba-shared::validation::tests` and `sba-server::auth::tests`.
- Integration test `end_to_end_student_and_admin_flows` verifying registration, duplicate phone `409` rejection, returning student access, and logout token revocation against PostgreSQL 18.
