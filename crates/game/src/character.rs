use bevy::prelude::*;
use sba_shared::{
    ARENA_HALF_EXTENT, CharacterMotionState, PLAYER_AIM_SPEED, PLAYER_GRAVITY, PLAYER_HEIGHT,
    PLAYER_JUMP_VELOCITY, PLAYER_RADIUS, PLAYER_SPRINT_SPEED, PLAYER_WALK_SPEED,
    player_spawn_points,
};

use crate::arena::ArenaColliders;

#[derive(Component)]
pub struct Player {
    pub velocity: Vec3,
    pub grounded: bool,
    pub yaw: f32,
    pub motion_state: CharacterMotionState,
    pub aiming: bool,
    pub anim_phase: f32,
    pub shoot_flash_timer: f32,
    pub active_weapon: usize,
}

#[derive(Component)]
pub struct CharacterPart {
    pub kind: LimbKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LimbKind {
    Torso,
    Head,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

#[derive(Resource, Default)]
pub struct VirtualInput {
    pub move_axis: Vec2,
    pub look_delta: Vec2,
    pub jump_pressed: bool,
    pub sprint_active: bool,
    pub aim_active: bool,
    pub fire_pressed: bool,
}

#[derive(Resource)]
pub struct CursorLockState {
    pub locked: bool,
    pub paused: bool,
    pub show_mobile_hud: bool,
}

impl Default for CursorLockState {
    fn default() -> Self {
        Self {
            locked: false,
            paused: false,
            show_mobile_hud: false,
        }
    }
}

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VirtualInput>()
            .init_resource::<CursorLockState>()
            .add_systems(Startup, spawn_player)
            .add_systems(Update, (player_movement_system, animate_character_rig));
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let spawn = player_spawn_points()[0];

    let armor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.16, 0.25),
        metallic: 0.4,
        perceptual_roughness: 0.45,
        ..default()
    });
    let accent_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.0, 0.83, 1.0),
        emissive: LinearRgba::new(0.0, 0.9, 1.3, 1.0),
        ..default()
    });
    let limb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.23, 0.31),
        perceptual_roughness: 0.6,
        ..default()
    });
    let weapon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.10, 0.13),
        metallic: 0.75,
        perceptual_roughness: 0.35,
        ..default()
    });

    commands
        .spawn((
            Player {
                velocity: Vec3::ZERO,
                grounded: false,
                yaw: 0.0,
                motion_state: CharacterMotionState::Idle,
                aiming: false,
                anim_phase: 0.0,
                shoot_flash_timer: 0.0,
                active_weapon: 0,
            },
            Transform::from_xyz(spawn[0], 0.0, spawn[2]),
            Visibility::default(),
        ))
        .with_children(|parent| {
            // Torso
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.52, 0.66, 0.28))),
                MeshMaterial3d(armor_mat.clone()),
                Transform::from_xyz(0.0, 1.05, 0.0),
                CharacterPart {
                    kind: LimbKind::Torso,
                },
            ));

            // Neon spine core strip
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.12, 0.42, 0.30))),
                MeshMaterial3d(accent_mat.clone()),
                Transform::from_xyz(0.0, 1.08, 0.0),
            ));

            // Head + Visor
            parent
                .spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.32, 0.32, 0.32))),
                    MeshMaterial3d(armor_mat),
                    Transform::from_xyz(0.0, 1.60, 0.0),
                    CharacterPart {
                        kind: LimbKind::Head,
                    },
                ))
                .with_children(|head| {
                    head.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.28, 0.10, 0.06))),
                        MeshMaterial3d(accent_mat),
                        Transform::from_xyz(0.0, 0.02, -0.16),
                    ));
                });

            // Left Arm
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.16, 0.56, 0.16))),
                MeshMaterial3d(limb_mat.clone()),
                Transform::from_xyz(-0.36, 1.06, 0.0),
                CharacterPart {
                    kind: LimbKind::LeftArm,
                },
            ));

            // Right Arm + Weapon
            parent
                .spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.16, 0.56, 0.16))),
                    MeshMaterial3d(limb_mat.clone()),
                    Transform::from_xyz(0.36, 1.06, 0.0),
                    CharacterPart {
                        kind: LimbKind::RightArm,
                    },
                ))
                .with_children(|arm| {
                    arm.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.09, 0.12, 0.72))),
                        MeshMaterial3d(weapon_mat),
                        Transform::from_xyz(0.0, -0.22, -0.34),
                    ));
                });

            // Left Leg
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.20, 0.72, 0.22))),
                MeshMaterial3d(limb_mat.clone()),
                Transform::from_xyz(-0.15, 0.36, 0.0),
                CharacterPart {
                    kind: LimbKind::LeftLeg,
                },
            ));

            // Right Leg
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.20, 0.72, 0.22))),
                MeshMaterial3d(limb_mat),
                Transform::from_xyz(0.15, 0.36, 0.0),
                CharacterPart {
                    kind: LimbKind::RightLeg,
                },
            ));
        });
}

fn player_movement_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    colliders: Res<ArenaColliders>,
    lock_state: Res<CursorLockState>,
    mut v_input: ResMut<VirtualInput>,
    mut query: Query<(&mut Player, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut player, mut transform)) = query.single_mut() else {
        return;
    };

    if lock_state.paused {
        return;
    }

    // Weapon switching keys 1-4
    if keys.just_pressed(KeyCode::Digit1) {
        player.active_weapon = 0;
    } else if keys.just_pressed(KeyCode::Digit2) {
        player.active_weapon = 1;
    } else if keys.just_pressed(KeyCode::Digit3) {
        player.active_weapon = 2;
    } else if keys.just_pressed(KeyCode::Digit4) {
        player.active_weapon = 3;
    }

    if player.shoot_flash_timer > 0.0 {
        player.shoot_flash_timer = (player.shoot_flash_timer - dt).max(0.0);
    }
    if (lock_state.locked && mouse_buttons.just_pressed(MouseButton::Left)) || v_input.fire_pressed {
        player.shoot_flash_timer = 0.14;
        v_input.fire_pressed = false;
    }

    // Input direction in camera-local XZ plane
    let mut input = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        input.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        input.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        input.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        input.x -= 1.0;
    }

    if v_input.move_axis.length_squared() > 0.01 {
        input += v_input.move_axis;
    }
    if input.length_squared() > 1.0 {
        input = input.normalize();
    }

    let aiming = mouse_buttons.pressed(MouseButton::Right) || v_input.aim_active;
    let sprinting = (keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) || v_input.sprint_active)
        && !aiming
        && input.y > 0.1;

    player.aiming = aiming;

    let move_speed = if aiming {
        PLAYER_AIM_SPEED
    } else if sprinting {
        PLAYER_SPRINT_SPEED
    } else {
        PLAYER_WALK_SPEED
    };

    let forward = Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos());
    let right = Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin());
    let wish_dir = forward * input.y + right * input.x;

    player.velocity.x = wish_dir.x * move_speed;
    player.velocity.z = wish_dir.z * move_speed;

    let want_jump = keys.just_pressed(KeyCode::Space) || v_input.jump_pressed;
    v_input.jump_pressed = false;
    if want_jump && player.grounded {
        player.velocity.y = PLAYER_JUMP_VELOCITY;
        player.grounded = false;
    }

    player.velocity.y -= PLAYER_GRAVITY * dt;

    // Resolve horizontal movement with AABB push-out and small step-up support
    let mut pos = transform.translation;
    let next_x = pos.x + player.velocity.x * dt;
    pos.x = next_x;
    resolve_horizontal(&mut pos, &colliders.boxes);

    let next_z = pos.z + player.velocity.z * dt;
    pos.z = next_z;
    resolve_horizontal(&mut pos, &colliders.boxes);

    // Resolve vertical movement & ground detection
    pos.y += player.velocity.y * dt;
    let mut grounded = false;
    let mut support_y = 0.0f32;

    for b in &colliders.boxes {
        let min = b.min();
        let max = b.max();
        let overlap_xz = pos.x + PLAYER_RADIUS > min[0]
            && pos.x - PLAYER_RADIUS < max[0]
            && pos.z + PLAYER_RADIUS > min[2]
            && pos.z - PLAYER_RADIUS < max[2];
        if !overlap_xz {
            continue;
        }

        // Landing on top surface
        if player.velocity.y <= 0.0 && pos.y <= max[1] && pos.y >= max[1] - 0.65 {
            support_y = support_y.max(max[1]);
            grounded = true;
        } else if player.velocity.y > 0.0
            && pos.y + PLAYER_HEIGHT > min[1]
            && pos.y < min[1]
        {
            // Head bump against ceiling
            pos.y = min[1] - PLAYER_HEIGHT;
            player.velocity.y = 0.0;
        }
    }

    if pos.y <= support_y {
        pos.y = support_y;
        player.velocity.y = 0.0;
        grounded = true;
    }

    pos.x = pos.x.clamp(-ARENA_HALF_EXTENT + 0.6, ARENA_HALF_EXTENT - 0.6);
    pos.z = pos.z.clamp(-ARENA_HALF_EXTENT + 0.6, ARENA_HALF_EXTENT - 0.6);

    player.grounded = grounded;
    transform.translation = pos;

    // Smoothly align character body with camera yaw when moving or aiming
    let horiz_speed = Vec2::new(player.velocity.x, player.velocity.z).length();
    if horiz_speed > 0.2 || aiming {
        let target_rot = Quat::from_rotation_y(player.yaw);
        transform.rotation = transform.rotation.slerp(target_rot, (14.0 * dt).min(1.0));
    }

    player.motion_state = if !grounded {
        if player.velocity.y > 0.4 {
            CharacterMotionState::Jump
        } else {
            CharacterMotionState::Fall
        }
    } else if horiz_speed < 0.2 {
        CharacterMotionState::Idle
    } else if sprinting {
        CharacterMotionState::Sprint
    } else if horiz_speed > 4.5 {
        CharacterMotionState::Run
    } else {
        CharacterMotionState::Walk
    };
}

fn resolve_horizontal(pos: &mut Vec3, boxes: &[sba_shared::ArenaBoxCollider]) {
    let step_tolerance = 0.55;
    for b in boxes {
        let min = b.min();
        let max = b.max();

        // Allow climbing low hill platforms smoothly if player feet are near the top
        if pos.y + step_tolerance >= max[1] && pos.y <= max[1] + 0.05 {
            continue;
        }

        if pos.y + PLAYER_HEIGHT <= min[1] || pos.y >= max[1] {
            continue;
        }

        let closest_x = pos.x.clamp(min[0], max[0]);
        let closest_z = pos.z.clamp(min[2], max[2]);
        let dx = pos.x - closest_x;
        let dz = pos.z - closest_z;
        let dist_sq = dx * dx + dz * dz;

        if dist_sq < PLAYER_RADIUS * PLAYER_RADIUS {
            let dist = dist_sq.sqrt();
            if dist > 0.0001 {
                let push = PLAYER_RADIUS - dist;
                pos.x += (dx / dist) * push;
                pos.z += (dz / dist) * push;
            } else {
                // Center inside box: push out along nearest horizontal axis
                let pen_left = (pos.x - min[0]).abs();
                let pen_right = (max[0] - pos.x).abs();
                let pen_back = (pos.z - min[2]).abs();
                let pen_front = (max[2] - pos.z).abs();
                let m = pen_left.min(pen_right).min(pen_back).min(pen_front);
                if m == pen_left {
                    pos.x = min[0] - PLAYER_RADIUS;
                } else if m == pen_right {
                    pos.x = max[0] + PLAYER_RADIUS;
                } else if m == pen_back {
                    pos.z = min[2] - PLAYER_RADIUS;
                } else {
                    pos.z = max[2] + PLAYER_RADIUS;
                }
            }
        }
    }
}

fn animate_character_rig(
    time: Res<Time>,
    mut player_q: Query<(&mut Player, &Children)>,
    mut parts_q: Query<(&CharacterPart, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let Ok((mut player, children)) = player_q.single_mut() else {
        return;
    };

    let (freq, amp) = match player.motion_state {
        CharacterMotionState::Idle => (2.0, 0.04),
        CharacterMotionState::Walk => (7.5, 0.35),
        CharacterMotionState::Run => (10.5, 0.55),
        CharacterMotionState::Sprint => (14.0, 0.78),
        CharacterMotionState::Jump | CharacterMotionState::Fall => (3.0, 0.25),
    };
    player.anim_phase += dt * freq;
    let swing = player.anim_phase.sin() * amp;

    for child in children.iter() {
        let Ok((part, mut tf)) = parts_q.get_mut(child) else {
            continue;
        };
        match part.kind {
            LimbKind::LeftLeg => {
                tf.rotation = Quat::from_rotation_x(swing);
            }
            LimbKind::RightLeg => {
                tf.rotation = Quat::from_rotation_x(-swing);
            }
            LimbKind::LeftArm => {
                tf.rotation = Quat::from_rotation_x(-swing * 0.7);
            }
            LimbKind::RightArm => {
                let aim_pitch = if player.aiming || player.shoot_flash_timer > 0.0 {
                    1.25 + player.shoot_flash_timer * 1.4
                } else {
                    0.55 + swing * 0.35
                };
                tf.rotation = Quat::from_rotation_x(aim_pitch);
            }
            LimbKind::Torso => {
                let bob = (player.anim_phase * 2.0).sin().abs() * amp * 0.06;
                tf.translation.y = 1.05 + bob;
            }
            LimbKind::Head => {
                let bob = (player.anim_phase * 2.0).sin().abs() * amp * 0.06;
                tf.translation.y = 1.60 + bob;
            }
        }
    }
}
