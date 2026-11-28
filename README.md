# Student Battle Arena

A 100% Rust-based 3D multiplayer gaming platform built for college students to compete in real-time browser-based 3D arena matches across semesters and engineering branches.

---

## Architecture (Cargo Workspace)

The repository is organized as a 4-crate Cargo workspace:

| Crate | Package | Role |
|---|---|---|
| `crates/shared` | `sba-shared` | Shared validation rules (full name, 10-digit Indian mobile, S1–S8), DTOs, and deterministic arena collider/spawn geometry |
| `crates/server` | `sba-server` | Axum REST API server, PostgreSQL + SQLx migrations, SHA-256 hashed temporary session cookies, Argon2id admin authentication, static/SPA serving |
| `crates/web` | `sba-web` | Leptos CSR WebAssembly frontend styled with Tailwind CSS (`Trunk` build) |
| `crates/game` | `sba-game` | Bevy 0.20 3D third-person arena client compiling to WebAssembly (`webgl2`) and native desktop |

---

## Completed Milestones

### Phase 1–3: Foundation, Website & 3D Arena (Completed)
1. **Cargo Workspace**: Configured `sba-shared`, `sba-server`, `sba-web`, and `sba-game`.
2. **PostgreSQL & SQLx Migrations**: Created `branches`, `semesters`, `students`, `game_sessions`, `admin_users`, `admin_sessions`, and `admin_audit_logs` with UUID primary keys, foreign keys, unique phone constraint, and seeded college branches + `S1`–`S8` semesters.
3. **Student Check-In & Access**: Registration and returning-student access using Full Name, 10-digit Indian mobile number, Semester (`S1`–`S8`), and dynamic Branch dropdown. Session tokens are generated with OS randomness and stored strictly as SHA-256 hashes via `HttpOnly` cookies (never exposed in URLs).
4. **Student Profile & Lobby**: Personal statistics dashboard, profile editing, logout/session revocation, and gaming lobby view.
5. **Admin Management Dashboard**: Separate Argon2id-authenticated admin portal for overview metrics, student search/filtering/adding/blocking/activating, branch management, and semester toggling with audit logging.
6. **Playable Bevy 3D Arena (`Campus Sector 01`)**:
   - Medium-sized 3D battlefield with perimeter walls, warehouse with doorway & interior crates, small town buildings, elevated hill terraces, trees, tactical cover walls, roads, weapon pickup pads, and player spawn pads.
   - Articulated third-person character with Idle, Walk, Run, Sprint, Jump, Fall, Reload, and Aim/Shoot animations.
   - Over-the-shoulder camera with pointer-lock orbit, ADS zoom, wall collision avoidance, adjustable sensitivity, and Low/Medium/High graphics presets.
   - Desktop controls (`WASD`, Mouse, `Shift`, `Space`, `Right-Click`, `R`, `1-4`, `Esc`) and responsive Mobile Touch HUD (virtual joystick, drag-to-look zone, Jump/Sprint/Aim/Reload/Fire buttons).
7. **Browser WebAssembly Build**: Compiles both `sba-web` (Leptos) and `sba-game` (Bevy WebGL2) to `wasm32-unknown-unknown` and serves them from `sba-server`.

### Phase 4: Combat System (Completed)
- **4 Weapons (`sba-shared::combat`)**: Assault Rifle (`AR-24`), Shotgun (`SG-12`, 8-pellet spread), Submachine Gun (`SMG-9`), and Sniper Rifle (`SR-50`) with damage, fire rate (RPM), reload time, magazine capacity, reserve ammo limit, range, pitch/yaw recoil, hip/ADS spread, and headshot multipliers.
- **Hitscan Combat & Arena Occlusion**: Camera-crosshair raycasting occluded by solid arena structures (`raycast_arena`) with separated body and head hitboxes (`raycast_combatant_hitbox`), tracer beams, muzzle flash, and surface/target impact sparks.
- **Recoil, Reload & Ammo Tracking**: Per-shot camera spring recoil recovery, dynamic crosshair spread expansion, `R`/button reload timers, auto-reload on empty magazine, and rotating 3D weapon pickup pads in the arena that restore full ammo.
- **Hit Indicators & 100 HP Elimination Rules**: Body/headshot X-hitmarkers, headshot/elimination/pickup feed banners, red incoming-damage screen vignette, Web Audio API procedural shooting/reload/hit/elimination audio, 100 HP health bars, duplicate-elimination protection, and autonomous arena combat bots (`Scout-01` .. `Sniper-05`) with patrol, return fire, and 4s respawn.

---

## Prerequisites

- Rust (`stable` toolchain + `wasm32-unknown-unknown` target)
- `trunk` (`v0.22.2+`)
- `wasm-bindgen-cli` (`v0.2.130`, matching `wasm-bindgen` crate version)
- `tailwindcss` standalone CLI (v4+)
- PostgreSQL 16+ (tested with PostgreSQL 18)

---

## Quick Start

### 1. Configure Environment

Copy `.env.example` to `.env` and adjust credentials if needed:

```powershell
Copy-Item .env.example .env
```
Default env:
`DATABASE_URL=postgres://postgres@127.0.0.1:55432/student_battle_arena`
`SERVER_ADDR=0.0.0.0:8085`
`SESSION_TTL_HOURS=24`
`ADMIN_SESSION_TTL_HOURS=8`
`ADMIN_USERNAME=admin`
`ADMIN_PASSWORD=Admin@Arena2026!`
`STATIC_DIR=crates/web/dist`
`COOKIE_SECURE=false`

Default dev settings:
- `DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/student_battle_arena`
- `SERVER_ADDR=0.0.0.0:8080`
- `ADMIN_USERNAME=admin`
- `ADMIN_PASSWORD=Admin@Arena2026!`

### 2. Build Browser WebAssembly Bundles

```powershell
.\scripts\build-wasm.ps1
# Or optimized release bundle:
.\scripts\build-wasm.ps1 -Release
```

This compiles `sba-game` to `wasm32-unknown-unknown`, generates `crates/web/public/game/sba_game.{js,wasm}` via `wasm-bindgen`, and builds the Leptos + Tailwind frontend into `crates/web/dist/`.

### 3. Run the Server

Start the project-local PostgreSQL 18 dev database (or point `.env` to your own PostgreSQL instance), then start the server (migrations and initial admin bootstrap run automatically):

```powershell
.\scripts\start-dev-db.ps1
cargo run --package sba-server
```

Open the configured server URL (default `http://127.0.0.1:8085` in `.env`, or `http://127.0.0.1:8080` if `SERVER_ADDR` is unset) in your desktop or mobile browser.

### 4. Run Tests

```powershell
# Unit & shared validation tests (no DB required)
cargo test --package sba-shared
cargo test --package sba-server --lib

# Full API + PostgreSQL integration tests (requires DATABASE_URL)
cargo test --workspace
```

---

### Phase 5: Multiplayer WebSocket Server & Real-Time Sync (Completed)
- **Shared Protocol & Deterministic Physics (`sba-shared::protocol`, `sba-shared::arena::step_player_movement`)**: Serde-typed `ClientWsMessage` / `ServerWsMessage` enums, `MAX_ROOM_PLAYERS = 20`, `SERVER_TICK_RATE_HZ = 20`, and shared AABB movement physics used by both server simulation and client prediction.
- **Rooms API & Migration (`202611280002_multiplayer_rooms.sql`, `routes/rooms.rs`)**: `game_rooms` & `suspicious_events` PostgreSQL tables, room creation (`2–20` players, `3/5/10/15/20` min durations), room-code joining (`SBAxxxx`), capacity enforcement, host start, and leave/reconnection support.
- **20 Hz Authoritative WebSocket Server (`multiplayer.rs`, `routes/ws.rs`)**: `/ws/game/:room_id` authenticating via `sba_session` cookie, running a 20 ticks/sec simulation task (`Waiting -> Countdown -> InProgress -> Finished`), validating movement, fire rate, ammo, camera origin, wall occlusion, 100 HP damage, assists, and anti-cheat rate limits.
- **Leptos Lobby & Bevy Networking (`pages/lobby.rs`, `crates/game/src/net.rs`)**: Live room browser, code join, room creation, and Bevy `MultiplayerPlugin` driving 20 Hz input transmission, local reconciliation, remote player interpolation/animation, remote tracers, and live match HUD.

## Phase Documentation

Detailed per-phase documentation is available in [`docs/phases/`](./docs/phases/README.md):
- [Phase 1: Workspace & Registration](./docs/phases/phase-1-workspace-and-registration.md) *(Completed)*
- [Phase 2: Website, Lobby & Admin](./docs/phases/phase-2-website-lobby-and-admin.md) *(Completed)*
- [Phase 3: Bevy 3D Arena](./docs/phases/phase-3-bevy-3d-arena.md) *(Completed)*
- [Phase 4: Combat System](./docs/phases/phase-4-combat-system.md) *(Completed)*
- [Phase 5: Multiplayer Server & Sync](./docs/phases/phase-5-multiplayer-server-and-sync.md) *(Completed)*
- [Phase 6: Match System & Scoring](./docs/phases/phase-6-match-timer-and-scoring.md) *(Pending)*
- [Phase 7: Live Leaderboard & Stats](./docs/phases/phase-7-live-leaderboard-and-stats.md) *(Pending)*
- [Phase 8: Tournaments & Anti-Cheat](./docs/phases/phase-8-tournaments-and-anticheat.md) *(Pending)*
- [Phase 9: Production Deployment](./docs/phases/phase-9-production-deployment.md) *(Pending)*
