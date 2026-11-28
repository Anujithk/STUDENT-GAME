use bevy::prelude::*;
use sba_shared::{
    ARENA_HALF_EXTENT, ClientWsMessage, FireRejectReason, HealthState, HitZone, MatchState,
    PLAYER_HEIGHT, WeaponId, deterministic_spread_pair, player_spawn_points, raycast_arena,
    raycast_combatant_hitbox, weapon_spawn_points,
};

use crate::{
    arena::ArenaColliders,
    audio::{SoundEffect, play_sound},
    camera::{CameraRecoil, ThirdPersonCamera},
    character::{CursorLockState, Player, VirtualInput},
    net::{NetSession, send_ws_message},
};

#[derive(Component)]
pub struct CombatBot {
    pub name: &'static str,
    pub spawn_index: usize,
    pub health: HealthState,
    pub patrol_center: Vec3,
    pub patrol_phase: f32,
    pub fire_cooldown: f32,
    pub hit_flash_timer: f32,
}

#[derive(Component)]
pub struct BotHealthFill {
    pub bot_entity: Entity,
}

#[derive(Component)]
pub struct WeaponPickupPad {
    pub weapon_id: WeaponId,
    pub cooldown_remaining: f32,
}

#[derive(Component)]
pub struct WeaponPickupVisual {
    pub pad_entity: Entity,
}

#[derive(Component)]
pub struct TracerFx {
    pub ttl: f32,
    pub max_ttl: f32,
}

#[derive(Component)]
pub struct ImpactSparkFx {
    pub ttl: f32,
}

#[derive(Resource)]
pub struct CombatMaterials {
    pub tracer_mesh: Handle<Mesh>,
    pub spark_mesh: Handle<Mesh>,
    pub player_tracer: Handle<StandardMaterial>,
    pub bot_tracer: Handle<StandardMaterial>,
    pub wall_spark: Handle<StandardMaterial>,
    pub target_spark: Handle<StandardMaterial>,
}

#[derive(Resource, Default)]
pub struct HitIndicatorState {
    pub hitmarker_timer: f32,
    pub hitmarker_headshot: bool,
    pub damage_vignette_timer: f32,
    pub banner_text: String,
    pub banner_timer: f32,
    pub banner_is_kill: bool,
    pub shot_counter: u64,
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HitIndicatorState>()
            .add_systems(Startup, (init_combat_materials, spawn_combat_bots, spawn_weapon_pickups))
            .add_systems(
                Update,
                (
                    handle_player_combat,
                    update_weapon_pickups,
                    update_combat_bots,
                    update_combat_vfx,
                ),
            );
    }
}

fn init_combat_materials(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let player_color = Color::srgb(0.0, 0.95, 1.0);
    let bot_color = Color::srgb(1.0, 0.32, 0.12);
    let wall_color = Color::srgb(1.0, 0.85, 0.35);
    let target_color = Color::srgb(1.0, 0.25, 0.12);

    commands.insert_resource(CombatMaterials {
        tracer_mesh: meshes.add(Cuboid::new(0.035, 0.035, 1.0)),
        spark_mesh: meshes.add(Sphere::new(0.12)),
        player_tracer: materials.add(StandardMaterial {
            base_color: player_color,
            emissive: LinearRgba::from(player_color) * 3.0,
            unlit: true,
            ..default()
        }),
        bot_tracer: materials.add(StandardMaterial {
            base_color: bot_color,
            emissive: LinearRgba::from(bot_color) * 3.0,
            unlit: true,
            ..default()
        }),
        wall_spark: materials.add(StandardMaterial {
            base_color: wall_color,
            emissive: LinearRgba::from(wall_color) * 2.5,
            unlit: true,
            ..default()
        }),
        target_spark: materials.add(StandardMaterial {
            base_color: target_color,
            emissive: LinearRgba::from(target_color) * 2.8,
            unlit: true,
            ..default()
        }),
    });
}

fn spawn_combat_bots(
    net: Res<NetSession>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if net.is_multiplayer() {
        return;
    }
    let spawns = player_spawn_points();
    let bot_specs: [(&str, usize); 5] = [
        ("Scout-01", 1),
        ("Vanguard-02", 2),
        ("Ranger-03", 3),
        ("Apex-04", 4),
        ("Sniper-05", 5),
    ];

    let body_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.14, 0.14),
        metallic: 0.35,
        perceptual_roughness: 0.5,
        ..default()
    });
    let head_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.42, 0.08),
        emissive: LinearRgba::new(0.8, 0.25, 0.0, 1.0),
        ..default()
    });
    let limb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.16, 0.18),
        perceptual_roughness: 0.65,
        ..default()
    });
    let hp_bg_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.05, 0.05, 0.08, 0.9),
        unlit: true,
        ..default()
    });
    let hp_fill_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.25, 0.22),
        emissive: LinearRgba::new(1.2, 0.2, 0.15, 1.0),
        unlit: true,
        ..default()
    });

    for (idx, (name, sp_idx)) in bot_specs.into_iter().enumerate() {
        let sp = spawns[sp_idx];
        let base_y = if sp_idx == 5 { 2.0 } else { 0.0 };
        let patrol_center = Vec3::new(sp[0], base_y, sp[2]);

        let bot_entity = commands
            .spawn((
                CombatBot {
                    name,
                    spawn_index: sp_idx,
                    health: HealthState::default(),
                    patrol_center,
                    patrol_phase: idx as f32 * 1.35,
                    fire_cooldown: 1.5 + idx as f32 * 0.4,
                    hit_flash_timer: 0.0,
                },
                Transform::from_translation(patrol_center),
                Visibility::default(),
            ))
            .id();

        commands.entity(bot_entity).with_children(|parent| {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.54, 0.68, 0.30))),
                MeshMaterial3d(body_mat.clone()),
                Transform::from_xyz(0.0, 1.05, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.32, 0.32, 0.32))),
                MeshMaterial3d(head_mat.clone()),
                Transform::from_xyz(0.0, 1.60, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.16, 0.56, 0.16))),
                MeshMaterial3d(limb_mat.clone()),
                Transform::from_xyz(-0.38, 1.06, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.16, 0.56, 0.16))),
                MeshMaterial3d(limb_mat.clone()),
                Transform::from_xyz(0.38, 1.06, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.20, 0.72, 0.22))),
                MeshMaterial3d(limb_mat.clone()),
                Transform::from_xyz(-0.15, 0.36, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.20, 0.72, 0.22))),
                MeshMaterial3d(limb_mat.clone()),
                Transform::from_xyz(0.15, 0.36, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.92, 0.10, 0.05))),
                MeshMaterial3d(hp_bg_mat.clone()),
                Transform::from_xyz(0.0, 2.08, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.88, 0.07, 0.07))),
                MeshMaterial3d(hp_fill_mat.clone()),
                Transform::from_xyz(0.0, 2.08, 0.0),
                BotHealthFill { bot_entity },
            ));
        });
    }
}

fn spawn_weapon_pickups(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let points = weapon_spawn_points();
    let colors = [
        Color::srgb(0.0, 0.83, 1.0),
        Color::srgb(1.0, 0.45, 0.0),
        Color::srgb(0.0, 1.0, 0.62),
        Color::srgb(0.85, 0.35, 1.0),
    ];

    for (idx, wp) in points.into_iter().enumerate() {
        let weapon_id = WeaponId::ALL[idx % WeaponId::ALL.len()];
        let mat = materials.add(StandardMaterial {
            base_color: colors[idx],
            emissive: LinearRgba::from(colors[idx]) * 1.4,
            metallic: 0.6,
            ..default()
        });

        let pad_entity = commands
            .spawn((
                WeaponPickupPad {
                    weapon_id,
                    cooldown_remaining: 0.0,
                },
                Transform::from_xyz(wp[0], wp[1], wp[2]),
                Visibility::default(),
            ))
            .id();

        let gun_len = match weapon_id {
            WeaponId::SniperRifle => 1.25,
            WeaponId::Shotgun => 0.92,
            WeaponId::AssaultRifle => 0.85,
            WeaponId::SubmachineGun => 0.62,
        };

        commands.entity(pad_entity).with_children(|parent| {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.14, 0.18, gun_len))),
                MeshMaterial3d(mat),
                Transform::from_xyz(0.0, 0.0, 0.0),
                WeaponPickupVisual { pad_entity },
            ));
        });
    }
}

fn handle_player_combat(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    colliders: Res<ArenaColliders>,
    lock_state: Res<CursorLockState>,
    fx_mats: Res<CombatMaterials>,
    net: Res<NetSession>,
    mut commands: Commands,
    mut v_input: ResMut<VirtualInput>,
    mut recoil: ResMut<CameraRecoil>,
    mut hit_state: ResMut<HitIndicatorState>,
    mut player_q: Query<(&mut Player, &mut Transform), Without<ThirdPersonCamera>>,
    cam_q: Query<&Transform, With<ThirdPersonCamera>>,
    mut bot_q: Query<(Entity, &mut CombatBot, &Transform), Without<Player>>,
) {
    let dt = time.delta_secs().min(0.05);

    if hit_state.hitmarker_timer > 0.0 {
        hit_state.hitmarker_timer = (hit_state.hitmarker_timer - dt).max(0.0);
    }
    if hit_state.damage_vignette_timer > 0.0 {
        hit_state.damage_vignette_timer = (hit_state.damage_vignette_timer - dt).max(0.0);
    }
    if hit_state.banner_timer > 0.0 {
        hit_state.banner_timer = (hit_state.banner_timer - dt).max(0.0);
    }

    let Ok((mut player, mut player_tf)) = player_q.single_mut() else {
        return;
    };

    if !player.health.alive {
        if !net.is_multiplayer() {
            player.health.respawn_timer -= dt;
            if player.health.respawn_timer <= 0.0 {
                player.health.respawn();
                let spawn = player_spawn_points()[0];
                player_tf.translation = Vec3::new(spawn[0], 0.0, spawn[2]);
                player.velocity = Vec3::ZERO;
                for slot in &mut player.loadout.slots {
                    slot.refill_full();
                }
                hit_state.banner_text = "RESPAWNED (100 HP)".to_string();
                hit_state.banner_timer = 1.6;
                hit_state.banner_is_kill = false;
            }
        }
        return;
    }

    if lock_state.paused {
        return;
    }

    if player.loadout.tick(dt) {
        play_sound(SoundEffect::Reload);
    }

    let switch_req = if keys.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if keys.just_pressed(KeyCode::Digit2) {
        Some(1)
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else if keys.just_pressed(KeyCode::Digit4) {
        Some(3)
    } else {
        None
    };
    if let Some(idx) = switch_req {
        player.loadout.switch_to(idx);
    }

    if keys.just_pressed(KeyCode::KeyR) || v_input.reload_pressed {
        v_input.reload_pressed = false;
        if player.loadout.active_mut().start_reload() {
            play_sound(SoundEffect::Reload);
            if net.is_multiplayer() {
                send_ws_message(&ClientWsMessage::PlayerReload);
            }
        }
    }

    // In multiplayer mode, block firing once match ends or before match starts
    if net.is_multiplayer() && net.room_status != Some(MatchState::InProgress) {
        v_input.fire_pressed = false;
        return;
    }

    let active_spec = player.loadout.active().spec();
    let mouse_trigger = if !lock_state.locked {
        false
    } else if active_spec.automatic {
        mouse_buttons.pressed(MouseButton::Left)
    } else {
        mouse_buttons.just_pressed(MouseButton::Left)
    };
    let touch_trigger = if active_spec.automatic {
        v_input.fire_held || v_input.fire_pressed
    } else {
        v_input.fire_pressed
    };
    v_input.fire_pressed = false;

    if !(mouse_trigger || touch_trigger) {
        return;
    }

    match player.loadout.active_mut().try_fire() {
        Ok(spec) => {
            player.shoot_flash_timer = 0.14;
            play_sound(SoundEffect::Shoot(spec.id));

            hit_state.shot_counter = hit_state.shot_counter.wrapping_add(1);
            let (rx, _) = deterministic_spread_pair(hit_state.shot_counter ^ 0xA5A5_5A5A);
            recoil.kick(spec.recoil_pitch, rx * spec.recoil_yaw);

            let Ok(cam_tf) = cam_q.single() else {
                return;
            };
            let ray_origin = cam_tf.translation;
            let cam_forward = *cam_tf.forward();
            let cam_right = *cam_tf.right();
            let cam_up = *cam_tf.up();

            let yaw_rot = Quat::from_rotation_y(player.yaw);
            let muzzle_pos = player_tf.translation + yaw_rot * Vec3::new(0.36, 1.32, -0.78);

            if net.is_multiplayer() {
                // Client plays immediate tracer preview; authoritative hit & damage happen on the server.
                send_ws_message(&ClientWsMessage::PlayerShoot {
                    seq: net.input_seq,
                    origin: ray_origin.to_array(),
                    dir: cam_forward.to_array(),
                    weapon_slot: player.loadout.active_index as u8,
                    aiming: player.aiming,
                });
                let wall_dist = raycast_arena(
                    ray_origin.to_array(),
                    cam_forward.to_array(),
                    spec.range_meters,
                    &colliders.boxes,
                )
                .unwrap_or(spec.range_meters);
                let preview_end = ray_origin + cam_forward * wall_dist;
                spawn_tracer(&mut commands, &fx_mats, muzzle_pos, preview_end, true);
                return;
            }

            let base_spread = if player.aiming {
                spec.spread_ads
            } else {
                spec.spread_hip
            };
            let move_penalty = if !player.grounded {
                0.025
            } else if Vec2::new(player.velocity.x, player.velocity.z).length() > 6.2 {
                0.015
            } else {
                0.0
            };
            let total_spread = base_spread + move_penalty;

            let mut any_hit = false;
            let mut any_headshot = false;
            let mut kill_banner: Option<String> = None;

            for pellet in 0..spec.pellets {
                let (sx, sy) = deterministic_spread_pair(
                    hit_state
                        .shot_counter
                        .wrapping_mul(31)
                        .wrapping_add(pellet as u64 + 1),
                );
                let ray_dir = (cam_forward
                    + cam_right * (sx * total_spread)
                    + cam_up * (sy * total_spread))
                    .normalize();

                let wall_dist = raycast_arena(
                    ray_origin.to_array(),
                    ray_dir.to_array(),
                    spec.range_meters,
                    &colliders.boxes,
                )
                .unwrap_or(spec.range_meters);

                let mut closest_bot: Option<(Entity, f32, HitZone)> = None;
                for (entity, bot, bot_tf) in &bot_q {
                    if !bot.health.alive {
                        continue;
                    }
                    let max_d = closest_bot.map(|b| b.1).unwrap_or(wall_dist);
                    if let Some((dist, zone)) = raycast_combatant_hitbox(
                        ray_origin.to_array(),
                        ray_dir.to_array(),
                        bot_tf.translation.to_array(),
                        max_d,
                    ) {
                        if dist > 1.2 {
                            closest_bot = Some((entity, dist, zone));
                        }
                    }
                }

                let impact_point = if let Some((bot_entity, dist, zone)) = closest_bot {
                    let hit_pt = ray_origin + ray_dir * dist;
                    if let Ok((_, mut bot, _)) = bot_q.get_mut(bot_entity) {
                        let dmg = spec.damage_for_zone(zone);
                        let is_head = zone == HitZone::Head;
                        if let Some(outcome) = bot.health.apply_damage(dmg, is_head) {
                            any_hit = true;
                            any_headshot |= is_head;
                            bot.hit_flash_timer = 0.16;

                            if outcome.eliminated {
                                player.health.eliminations += 1;
                                player.health.score += outcome.points_awarded as i64;
                                bot.health.respawn_timer = 4.0;
                                kill_banner = Some(format!(
                                    "ELIMINATED {} +{} PTS{}",
                                    bot.name,
                                    outcome.points_awarded,
                                    if outcome.headshot { " (HEADSHOT)" } else { "" }
                                ));
                            }
                        }
                    }
                    spawn_impact_spark(&mut commands, &fx_mats, hit_pt, true);
                    hit_pt
                } else {
                    let hit_pt = ray_origin + ray_dir * wall_dist;
                    if wall_dist < spec.range_meters {
                        spawn_impact_spark(&mut commands, &fx_mats, hit_pt, false);
                    }
                    hit_pt
                };

                spawn_tracer(&mut commands, &fx_mats, muzzle_pos, impact_point, true);
            }

            if any_hit {
                hit_state.hitmarker_timer = 0.20;
                hit_state.hitmarker_headshot = any_headshot;
                if kill_banner.is_some() {
                    play_sound(SoundEffect::Elimination);
                } else if any_headshot {
                    play_sound(SoundEffect::Headshot);
                } else {
                    play_sound(SoundEffect::HitMarker);
                }
            }
            if let Some(banner) = kill_banner {
                hit_state.banner_text = banner;
                hit_state.banner_timer = 2.2;
                hit_state.banner_is_kill = true;
            } else if any_headshot {
                hit_state.banner_text = "HEADSHOT!".to_string();
                hit_state.banner_timer = 0.9;
                hit_state.banner_is_kill = false;
            }
        }
        Err(FireRejectReason::EmptyMagazine) => {
            play_sound(SoundEffect::EmptyClick);
            if player.loadout.active_mut().start_reload() {
                play_sound(SoundEffect::Reload);
            }
        }
        Err(FireRejectReason::Cooldown | FireRejectReason::Reloading) => {}
    }
}

fn update_weapon_pickups(
    time: Res<Time>,
    mut hit_state: ResMut<HitIndicatorState>,
    mut player_q: Query<(&mut Player, &Transform), (Without<WeaponPickupVisual>, Without<WeaponPickupPad>)>,
    mut pad_q: Query<(Entity, &mut WeaponPickupPad, &Transform), (Without<Player>, Without<WeaponPickupVisual>)>,
    mut vis_q: Query<(&WeaponPickupVisual, &mut Transform, &mut Visibility), (Without<WeaponPickupPad>, Without<Player>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut player, player_tf)) = player_q.single_mut() else {
        return;
    };

    for (pad_entity, mut pad, pad_tf) in &mut pad_q {
        if pad.cooldown_remaining > 0.0 {
            pad.cooldown_remaining = (pad.cooldown_remaining - dt).max(0.0);
        } else if player.health.alive {
            let dist = player_tf.translation.distance(Vec3::new(
                pad_tf.translation.x,
                player_tf.translation.y,
                pad_tf.translation.z,
            ));
            if dist <= 1.85 {
                let idx = pad.weapon_id.index();
                player.loadout.slots[idx].refill_full();
                player.loadout.switch_to(idx);
                pad.cooldown_remaining = 15.0;
                play_sound(SoundEffect::WeaponPickup);
                hit_state.banner_text =
                    format!("PICKED UP {} (FULL AMMO)", pad.weapon_id.spec().name.to_uppercase());
                hit_state.banner_timer = 1.8;
                hit_state.banner_is_kill = false;
            }
        }

        for (vis, mut vis_tf, mut vis_flag) in &mut vis_q {
            if vis.pad_entity == pad_entity {
                if pad.cooldown_remaining > 0.0 {
                    *vis_flag = Visibility::Hidden;
                } else {
                    *vis_flag = Visibility::Inherited;
                    vis_tf.rotate_y(dt * 1.8);
                    vis_tf.translation.y = (time.elapsed_secs() * 2.4).sin() * 0.14;
                }
            }
        }
    }
}

fn update_combat_bots(
    time: Res<Time>,
    colliders: Res<ArenaColliders>,
    lock_state: Res<CursorLockState>,
    fx_mats: Res<CombatMaterials>,
    net: Res<NetSession>,
    mut commands: Commands,
    mut hit_state: ResMut<HitIndicatorState>,
    mut player_q: Query<(&mut Player, &Transform), Without<CombatBot>>,
    mut bot_q: Query<(Entity, &mut CombatBot, &mut Transform, &mut Visibility)>,
    mut hp_fill_q: Query<(&BotHealthFill, &mut Transform), (Without<CombatBot>, Without<Player>)>,
) {
    if lock_state.paused || net.is_multiplayer() {
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let Ok((mut player, player_tf)) = player_q.single_mut() else {
        return;
    };

    let spawns = player_spawn_points();

    for (bot_entity, mut bot, mut bot_tf, mut bot_vis) in &mut bot_q {
        if bot.hit_flash_timer > 0.0 {
            bot.hit_flash_timer = (bot.hit_flash_timer - dt).max(0.0);
        }

        if !bot.health.alive {
            bot.health.respawn_timer -= dt;
            if bot.health.respawn_timer > 3.2 {
                bot_tf.rotation = bot_tf
                    .rotation
                    .slerp(Quat::from_rotation_x(1.45), (12.0 * dt).min(1.0));
            } else {
                *bot_vis = Visibility::Hidden;
            }
            if bot.health.respawn_timer <= 0.0 {
                bot.health.respawn();
                let sp = spawns[bot.spawn_index % spawns.len()];
                let base_y = if bot.spawn_index == 5 { 2.0 } else { 0.0 };
                bot_tf.translation = Vec3::new(sp[0], base_y, sp[2]);
                bot_tf.rotation = Quat::IDENTITY;
                bot_tf.scale = Vec3::ONE;
                *bot_vis = Visibility::Inherited;
            }
            continue;
        }

        *bot_vis = Visibility::Inherited;
        bot_tf.scale = Vec3::splat(1.0 + bot.hit_flash_timer * 0.35);

        bot.patrol_phase += dt * 0.75;
        let target_x = (bot.patrol_center.x + bot.patrol_phase.sin() * 3.8)
            .clamp(-ARENA_HALF_EXTENT + 2.0, ARENA_HALF_EXTENT - 2.0);
        let target_z = (bot.patrol_center.z + (bot.patrol_phase * 0.5).cos() * 3.2)
            .clamp(-ARENA_HALF_EXTENT + 2.0, ARENA_HALF_EXTENT - 2.0);
        let desired = Vec3::new(target_x, bot.patrol_center.y, target_z);
        let step = desired - bot_tf.translation;
        if step.length_squared() > 0.01 {
            let next_pos = bot_tf.translation + step.normalize() * (2.2 * dt);
            let blocked = colliders.boxes.iter().any(|b| {
                let min = b.min();
                let max = b.max();
                next_pos.y + PLAYER_HEIGHT > min[1]
                    && next_pos.y < max[1] - 0.1
                    && next_pos.x > min[0] - 0.5
                    && next_pos.x < max[0] + 0.5
                    && next_pos.z > min[2] - 0.5
                    && next_pos.z < max[2] + 0.5
            });
            if !blocked {
                bot_tf.translation = next_pos;
            }
        }

        let to_player =
            (player_tf.translation + Vec3::Y * 1.1) - (bot_tf.translation + Vec3::Y * 1.35);
        let dist = to_player.length();
        if dist > 1.0 && dist < 38.0 {
            let flat_dir = Vec3::new(to_player.x, 0.0, to_player.z).normalize_or_zero();
            if flat_dir.length_squared() > 0.0 {
                let look_yaw = (-flat_dir.x).atan2(-flat_dir.z);
                bot_tf.rotation = bot_tf
                    .rotation
                    .slerp(Quat::from_rotation_y(look_yaw), (6.0 * dt).min(1.0));
            }

            if player.health.alive {
                bot.fire_cooldown -= dt;
                if bot.fire_cooldown <= 0.0 {
                    bot.fire_cooldown = 1.65 + (bot.spawn_index as f32) * 0.25;
                    let origin = bot_tf.translation + Vec3::Y * 1.35;
                    let dir = to_player.normalize();
                    let wall_d = raycast_arena(
                        origin.to_array(),
                        dir.to_array(),
                        dist,
                        &colliders.boxes,
                    );
                    if wall_d.is_none() {
                        let (sx, _) = deterministic_spread_pair(
                            (time.elapsed_secs() * 1000.0) as u64 + bot.spawn_index as u64,
                        );
                        let end_pt = player_tf.translation + Vec3::new(sx * 0.7, 1.05, 0.0);
                        spawn_tracer(&mut commands, &fx_mats, origin, end_pt, false);

                        if sx.abs() < 0.36 {
                            if let Some(outcome) = player.health.apply_damage(10, false) {
                                hit_state.damage_vignette_timer = 0.35;
                                play_sound(SoundEffect::PlayerDamaged);
                                if outcome.eliminated {
                                    player.health.respawn_timer = 3.0;
                                    hit_state.banner_text =
                                        format!("ELIMINATED BY {} — RESPAWNING", bot.name);
                                    hit_state.banner_timer = 3.0;
                                    hit_state.banner_is_kill = false;
                                }
                            }
                        }
                    }
                }
            }
        }

        let hp_ratio = (bot.health.hp as f32 / bot.health.max_hp as f32).clamp(0.0, 1.0);
        for (fill, mut fill_tf) in &mut hp_fill_q {
            if fill.bot_entity == bot_entity {
                fill_tf.scale.x = hp_ratio.max(0.001);
                fill_tf.translation.x = -(1.0 - hp_ratio) * 0.44;
            }
        }
    }
}

pub fn spawn_tracer(
    commands: &mut Commands,
    fx_mats: &CombatMaterials,
    start: Vec3,
    end: Vec3,
    is_player: bool,
) {
    let delta = end - start;
    let len = delta.length();
    if len < 0.1 {
        return;
    }
    let mid = (start + end) * 0.5;
    let rot = Quat::from_rotation_arc(Vec3::Z, delta / len);
    let mat = if is_player {
        fx_mats.player_tracer.clone()
    } else {
        fx_mats.bot_tracer.clone()
    };
    commands.spawn((
        Mesh3d(fx_mats.tracer_mesh.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(mid)
            .with_rotation(rot)
            .with_scale(Vec3::new(1.0, 1.0, len)),
        TracerFx {
            ttl: 0.08,
            max_ttl: 0.08,
        },
    ));
}

pub fn spawn_impact_spark(
    commands: &mut Commands,
    fx_mats: &CombatMaterials,
    pos: Vec3,
    is_target: bool,
) {
    let mat = if is_target {
        fx_mats.target_spark.clone()
    } else {
        fx_mats.wall_spark.clone()
    };
    commands.spawn((
        Mesh3d(fx_mats.spark_mesh.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(pos).with_scale(Vec3::splat(if is_target { 1.3 } else { 0.8 })),
        ImpactSparkFx { ttl: 0.18 },
    ));
}

fn update_combat_vfx(
    time: Res<Time>,
    mut commands: Commands,
    mut tracer_q: Query<(Entity, &mut TracerFx, &mut Transform)>,
    mut spark_q: Query<(Entity, &mut ImpactSparkFx, &mut Transform), Without<TracerFx>>,
) {
    let dt = time.delta_secs();
    for (entity, mut fx, mut tf) in &mut tracer_q {
        fx.ttl -= dt;
        if fx.ttl <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            let ratio = (fx.ttl / fx.max_ttl).clamp(0.1, 1.0);
            tf.scale.x = ratio;
            tf.scale.y = ratio;
        }
    }

    for (entity, mut fx, mut tf) in &mut spark_q {
        fx.ttl -= dt;
        if fx.ttl <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            tf.scale = Vec3::splat((fx.ttl / 0.18).clamp(0.1, 1.0));
        }
    }
}

#[cfg(test)]
mod schedule_tests {
    use super::*;
    use bevy::input::mouse::AccumulatedMouseMotion;
    use bevy::pbr::StandardMaterial;

    #[test]
    fn all_game_plugins_initialize_and_tick_without_ecs_conflicts() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<Touches>()
            .add_plugins((
                crate::arena::ArenaPlugin,
                crate::character::CharacterPlugin,
                crate::camera::CameraPlugin,
                crate::combat::CombatPlugin,
                crate::net::MultiplayerPlugin,
                crate::hud::HudPlugin,
            ));

        // Running two update ticks executes Startup and Update schedules cleanly,
        // catching any Bevy B0001 query access conflict or missing resource panic.
        app.update();
        app.update();
    }
}
