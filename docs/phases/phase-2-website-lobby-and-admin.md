# Phase 2: Esports Website, Gaming Lobby & Admin Dashboard

**Status:** Completed

## Objectives
- Build a responsive dark esports-themed web platform in Leptos + Tailwind CSS (`wasm32-unknown-unknown`).
- Provide student profiles, leaderboard previews, gaming lobby navigation, and a separate administrator management console.

## Implemented Components

### 1. Visual Theme & Navigation (`crates/web/styles/tailwind.css`, `crates/web/src/components/navbar.rs`)
- Charcoal/black surfaces (`#070A10`, `#0B101B`) with electric blue (`#00D4FF`), neon green (`#00FF9D`), and orange (`#FF6B00`) accents.
- Responsive desktop & mobile drawer navigation (`Home`, `Play Game`, `Game Rooms`, `Leaderboard`, `Tournaments`, `My Profile`, `Admin`).

### 2. Student-Facing Pages (`crates/web/src/pages/`)
- **Landing Page (`home.rs`)**: Hero CTA, live API/database health indicator, How to Play cards, Top Campus Competitors leaderboard preview (`GET /api/leaderboard/preview`), and upcoming competition highlights.
- **Check-In Page (`register.rs`)**: Toggle between New Student Registration and Returning Student Access with dynamic DB-driven Branch and Semester dropdowns.
- **Student Profile (`profile.rs`)**: Displays rank, total score, matches, wins, kills, deaths, highest score, win percentage, editable student details (`PATCH /api/students/me`), and logout.
- **Gaming Lobby (`lobby.rs`)**: Player card and room browser (upgraded in Phase 5 with real multiplayer room creation, code joining, and waiting rosters).

### 3. Separate Administrator Dashboard (`crates/server/src/routes/admin.rs`, `crates/web/src/pages/admin.rs`)
- Isolated Argon2id login (`POST /api/admin/login`) issuing `sba_admin_session` cookie (student sessions are strictly rejected with `401 Unauthorized`).
- Overview counts (`GET /api/admin/dashboard`), student search/branch/semester filtering, quick student creation, block/activate status toggles (automatically revoking active game sessions on block), branch management (`GET`/`POST`/`PATCH /api/admin/branches`), and semester toggling (`GET`/`PATCH /api/admin/semesters`).
- Every admin mutation records an immutable entry in `admin_audit_logs`.

## Verification
- Trunk WASM compilation (`crates/web/dist/`).
- Integration tests verifying `401` guard on student access to `/api/admin/dashboard`, admin login, student blocking + session revocation, and branch creation.
