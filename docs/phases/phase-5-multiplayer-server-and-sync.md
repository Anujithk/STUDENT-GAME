# Phase 5: Multiplayer WebSocket Server & Real-Time Sync

**Status:** Completed

## Objectives
- Implement an authoritative 20 Hz Rust multiplayer server over Axum WebSockets for up to 20 students per match.
- Synchronize movement, weapon states, hitscan combat, health, eliminations, and match scores in real time with client-side prediction and remote interpolation.

## Implemented Components

### 1. Shared Protocol & Deterministic Physics (`crates/shared/src/protocol.rs`, `crates/shared/src/arena.rs`)
- Shared constants: `MAX_ROOM_PLAYERS = 20`, `SERVER_TICK_RATE_HZ = 20` (`50ms` tick), `DEFAULT_COUNTDOWN_SECS = 30`, `MAX_WS_MESSAGE_BYTES = 16 KB`.
- Serde-typed `ClientWsMessage` (`player:input`, `player:shoot`, `player:reload`, `player:jump`, `player:aim`, `room:ready`, `room:leave`, `player:heartbeat`) and `ServerWsMessage` (`room:joined`, `player:joined`, `player:left`, `player:state`, `game:countdown`, `game:started`, `game:timer`, `player:shot`, `player:damaged`, `player:eliminated`, `score:updated`, `leaderboard:updated`, `game:finished`, `game:results`, `error`).
- Shared `step_player_movement` deterministic AABB physics step used identically by both the 20 Hz server and Bevy client prediction.

### 2. PostgreSQL Schema & Room APIs (`crates/server/migrations/202611280002_multiplayer_rooms.sql`, `routes/rooms.rs`)
- Added `game_rooms` and `suspicious_events` tables.
- Room endpoints: `GET /api/rooms`, `POST /api/rooms`, `POST /api/rooms/join-code`, `GET /api/rooms/:id`, `POST /api/rooms/:id/join`, `POST /api/rooms/:id/leave`, `POST /api/rooms/:id/start`.

### 3. Authoritative Game Server & Anti-Cheat (`crates/server/src/multiplayer.rs`, `routes/ws.rs`)
- WebSocket endpoint `/ws/game/:room_id` authenticating via `sba_session` HttpOnly cookie, rejecting unauthorized upgrades, enforcing 16 KB message size limits, and limiting capacity to 20 players.
- Dedicated 20 Hz Tokio simulation task per room advancing `Waiting -> Countdown (30s) -> InProgress -> Finished`.
- Server-authoritative hitscan combat: validates shooter alive state, weapon cooldown, ammo, reload state, camera-origin plausibility (`<= 7.5m`), arena wall occlusion, and victim head/body hitboxes while tracking 10s assist windows.
- Logs abnormal packet rates, fire-rate spam, or invalid shot origins to `suspicious_events` without auto-banning.

### 4. Leptos Lobby & Bevy Network Client (`crates/web/src/pages/lobby.rs`, `crates/game/src/net.rs`)
- Lobby room browser supporting room creation (mode, 2–20 players, 3/5/10/15/20 min durations), joining via room code (`SBAxxxx`), viewing waiting players, starting matches, and deploying to `/play?room=<id>`.
- Bevy `MultiplayerPlugin` connecting via `web_sys::WebSocket`, sending 20 Hz `player:input` packets, reconciling local state against `player:state`, interpolating remote player rigs/animations/HP bars, rendering remote `player:shot` tracers, and displaying live room/countdown/timer HUD status.

## Verification
- Full 20-client WebSocket load & integration test (`room_capacity_20_players_and_multiplayer_ws_simulation` in `crates/server/tests/multiplayer_tests.rs`): verifies room creation, 20-player capacity + 21st player rejection (`409`), unauthorized WS rejection, 20 simultaneous WebSocket clients receiving `room:joined`, `game:started`, and 20 Hz `player:state` snapshots, and clean `room:leave`.
