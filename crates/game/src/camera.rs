use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use sba_shared::WeaponId;

use crate::{
    arena::{ArenaColliders, GraphicsSettings},
    character::{CursorLockState, Player, VirtualInput},
};

#[derive(Component)]
pub struct ThirdPersonCamera {
    pub pitch: f32,
    pub distance: f32,
}

#[derive(Resource, Default)]
pub struct CameraRecoil {
    pub pitch_offset: f32,
    pub yaw_offset: f32,
}

impl CameraRecoil {
    pub fn kick(&mut self, pitch: f32, yaw: f32) {
        self.pitch_offset = (self.pitch_offset + pitch).min(0.28);
        self.yaw_offset = (self.yaw_offset + yaw).clamp(-0.14, 0.14);
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRecoil>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, (handle_cursor_and_pause, third_person_camera_system));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 62.0_f32.to_radians(),
            ..default()
        }),
        ThirdPersonCamera {
            pitch: -0.22,
            distance: 4.8,
        },
        Transform::from_xyz(0.0, 3.0, 22.0).looking_at(Vec3::new(0.0, 1.5, 16.0), Vec3::Y),
    ));
}

fn handle_cursor_and_pause(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut lock_state: ResMut<CursorLockState>,
    mut cursor_q: Query<&mut CursorOptions, With<Window>>,
) {
    let Ok(mut cursor) = cursor_q.single_mut() else {
        return;
    };

    if keys.just_pressed(KeyCode::Escape) {
        lock_state.paused = !lock_state.paused;
        if lock_state.paused {
            lock_state.locked = false;
            cursor.visible = true;
            cursor.grab_mode = CursorGrabMode::None;
        }
    }

    if !lock_state.paused
        && !lock_state.show_mobile_hud
        && mouse_buttons.just_pressed(MouseButton::Left)
        && !lock_state.locked
    {
        lock_state.locked = true;
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

fn third_person_camera_system(
    time: Res<Time>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    settings: Res<GraphicsSettings>,
    lock_state: Res<CursorLockState>,
    colliders: Res<ArenaColliders>,
    mut recoil: ResMut<CameraRecoil>,
    mut v_input: ResMut<VirtualInput>,
    mut player_q: Query<(&mut Player, &Transform), Without<ThirdPersonCamera>>,
    mut cam_q: Query<(&mut ThirdPersonCamera, &mut Transform, &mut Projection)>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut player, player_tf)) = player_q.single_mut() else {
        return;
    };
    let Ok((mut cam, mut cam_tf, mut projection)) = cam_q.single_mut() else {
        return;
    };

    // Spring-back camera recoil recovery
    let decay = (-11.0 * dt).exp();
    recoil.pitch_offset *= decay;
    recoil.yaw_offset *= decay;

    if !lock_state.paused {
        let mut delta = Vec2::ZERO;
        if lock_state.locked {
            delta += mouse_motion.delta * 0.0024 * settings.sensitivity;
        }
        if v_input.look_delta.length_squared() > 0.0 {
            delta += v_input.look_delta * 0.0045 * settings.sensitivity;
            v_input.look_delta = Vec2::ZERO;
        }

        player.yaw -= delta.x;
        cam.pitch = (cam.pitch - delta.y).clamp(-1.05, 0.55);
    }

    let is_sniper = player.loadout.active().weapon_id == WeaponId::SniperRifle;
    let target_dist = if player.aiming {
        if is_sniper { 2.05 } else { 2.65 }
    } else {
        4.85
    };
    cam.distance = cam.distance + (target_dist - cam.distance) * (10.0 * dt).min(1.0);

    if let Projection::Perspective(ref mut persp) = *projection {
        let target_fov = if player.aiming {
            if is_sniper {
                32.0_f32.to_radians()
            } else {
                46.0_f32.to_radians()
            }
        } else {
            62.0_f32.to_radians()
        };
        persp.fov = persp.fov + (target_fov - persp.fov) * (10.0 * dt).min(1.0);
    }

    let effective_yaw = player.yaw + recoil.yaw_offset;
    let effective_pitch = (cam.pitch + recoil.pitch_offset).clamp(-1.12, 0.65);

    let yaw_rot = Quat::from_rotation_y(effective_yaw);
    let pitch_rot = Quat::from_rotation_x(effective_pitch);
    let cam_rot = yaw_rot * pitch_rot;

    let shoulder_offset = yaw_rot * Vec3::new(if player.aiming { 0.62 } else { 0.72 }, 1.62, 0.0);
    let pivot = player_tf.translation + shoulder_offset;
    let ideal_dir = cam_rot * Vec3::Z;

    let safe_dist = compute_safe_camera_distance(pivot, ideal_dir, cam.distance, &colliders.boxes);
    let desired_pos = pivot + ideal_dir * safe_dist;

    cam_tf.translation = cam_tf.translation.lerp(
        Vec3::new(desired_pos.x, desired_pos.y.max(0.45), desired_pos.z),
        (22.0 * dt).min(1.0),
    );
    let look_target = pivot + (cam_rot * Vec3::new(0.0, 0.0, -30.0));
    cam_tf.look_at(look_target, Vec3::Y);
}

fn compute_safe_camera_distance(
    origin: Vec3,
    dir: Vec3,
    max_dist: f32,
    boxes: &[sba_shared::ArenaBoxCollider],
) -> f32 {
    let steps = 12;
    let margin = 0.28;
    for i in 1..=steps {
        let t = (i as f32 / steps as f32) * max_dist;
        let sample = origin + dir * t;
        for b in boxes {
            let min = b.min();
            let max = b.max();
            if sample.x > min[0] - margin
                && sample.x < max[0] + margin
                && sample.y > min[1] - margin
                && sample.y < max[1] + margin
                && sample.z > min[2] - margin
                && sample.z < max[2] + margin
            {
                return (t - 0.35).max(0.8);
            }
        }
    }
    max_dist
}
