# Phase 3: Bevy 3D Arena, Character & Controls

**Status:** Completed

## Objectives
- Create an original playable 3D third-person arena in Bevy (`0.20.1`) compiled to WebAssembly (`webgl2`) and native desktop.
- Support both desktop keyboard/mouse controls and responsive mobile touch controls.

## Implemented Components

### 1. Shared Arena Layout (`crates/shared/src/arena.rs`)
- `Campus Sector 01` deterministic 120m × 120m arena (`ARENA_HALF_EXTENT = 60.0`):
  - 4 perimeter walls.
  - North-West Warehouse with side walls, front doorway split, roof, and interior crates.
  - 3 East Small Town buildings.
  - South-West stepped hill terraces (`HillPlatform`) with smooth step-up support (`0.55m`).
  - Central tactical cover walls, crates, roadside barriers, and 10 trees.
  - 8 player spawn points (`player_spawn_points`) and 4 weapon pickup pads (`weapon_spawn_points`).

### 2. 3D Rendering & Graphics Presets (`crates/game/src/arena.rs`)
- Bevy PBR materials for asphalt cross-roads, glowing cyan lane dashes, grass quadrants, concrete, steel, urban masonry, wood, foliage, and emissive spawn/weapon pads.
- `Low`, `Medium`, and `High` graphics presets synced from browser `localStorage` or keyboard shortcuts (`F1`–`F3`), toggling directional shadow maps and fill lighting.

### 3. Third-Person Character & Camera (`crates/game/src/character.rs`, `crates/game/src/camera.rs`)
- Articulated third-person character rig (torso, neon core strip, head + visor, left/right arms, held weapon, left/right legs) with procedural animation states (`Idle`, `Walk`, `Run`, `Sprint`, `Jump`, `Fall`).
- Over-the-shoulder camera with pointer-lock orbit on desktop, touch drag-to-look on mobile, smooth ADS aim/zoom (`Right Mouse`), adjustable sensitivity, and ray-marched camera wall collision avoidance.

### 4. Desktop & Mobile Controls (`crates/game/src/hud.rs`, `crates/web/src/pages/play.rs`)
- Desktop: `WASD` movement, `Shift` sprint, `Space` jump, `Mouse` orbit, `Right-Click` aim, `Esc` pause/release cursor.
- Mobile: Auto-detected (or toggleable) virtual movement joystick, right-side drag-to-look pad, and touch action buttons (`JUMP`, `SPRINT`, `AIM`, `FIRE`).
- WebGL2 capability check in `play.rs` with graceful fallback message on unsupported devices.
