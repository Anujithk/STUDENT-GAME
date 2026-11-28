# Phase 4: Combat System (Weapons, Hitscan, Recoil & 100 HP)

**Status:** Completed

## Objectives
- Implement 4 distinct weapons with full ballistic/ammo attributes, hitscan raycasting, recoil, reload states, hit indicators, shooting audio, and 100 HP elimination rules.

## Implemented Components

### 1. Shared Combat Engine (`crates/shared/src/combat.rs`)
- **4 Initial Weapons (`WeaponId`, `WeaponSpec`)**:
  - **Assault Rifle (`AR-24`)**: 24 dmg (1.75x headshot), 600 RPM, 2.0s reload, 30/120 ammo, 95m range, automatic.
  - **Shotgun (`SG-12`)**: 14 dmg × 8 pellets (1.5x headshot), 75 RPM, 2.4s reload, 8/32 ammo, 30m range, semi-auto.
  - **Submachine Gun (`SMG-9`)**: 16 dmg (1.5x headshot), 850 RPM, 1.6s reload, 35/140 ammo, 55m range, automatic.
  - **Sniper Rifle (`SR-50`)**: 75 dmg (2.0x headshot = 150 dmg), 48 RPM, 2.8s reload, 5/20 ammo, 160m range, semi-auto.
- **Ammo & Reload State Machine (`WeaponSlotState`, `WeaponLoadout`)**: Tracks magazine vs reserve ammunition, fire-rate cooldowns, reload progress, cancellation on weapon switch, and full refills.
- **Deterministic Hitscan & Hitboxes (`raycast_arena`, `raycast_combatant_hitbox`)**: Slab-method ray-vs-AABB intersection occluded by solid arena geometry, distinguishing `HitZone::Body` and `HitZone::Head`.
- **100 HP Damage & Elimination Guard (`HealthState::apply_damage`)**: Prevents duplicate eliminations on dead targets, awards `100` elimination points + `50` headshot bonus, and manages respawns.

### 2. Bevy 3D Combat, VFX, Audio & HUD (`crates/game/src/combat.rs`, `camera.rs`, `audio.rs`, `hud.rs`)
- Camera-crosshair hitscan raycasting with ADS vs hip-fire spread, movement/airborne spread penalties, and cached GPU tracer/spark materials (`CombatMaterials`).
- Spring-recovered camera recoil (`CameraRecoil`) + distinct Sniper ADS zoom (`32°` FOV).
- Rotating 3D weapon pickup pads (`WeaponPickupPad`) with 15-second respawn timers.
- Dynamic 4-tick crosshair, white/crimson hitmarker box, headshot/kill/pickup HUD banners, red damage vignette, `100 HP` bar, and mobile `RELOAD` + hold-to-`FIRE` controls.
- Web Audio API synthesizer (`crates/game/src/audio.rs`) generating per-weapon shots, reloads, empty clicks, hitmarkers, headshots, eliminations, pickups, and damage thuds.
- 5 autonomous practice bots (`Scout-01` through `Sniper-05`) with floating HP bars, patrol paths, line-of-sight return fire, collapse animation, and 4s respawn (active in Solo Practice mode).

## Verification
- 4 unit tests in `sba-shared::combat::tests` verifying weapon specs, cooldown/reload state transitions, arena wall occlusion + head/body hitboxes, and 100 HP duplicate-elimination protection.
