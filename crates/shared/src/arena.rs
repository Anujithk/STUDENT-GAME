use serde::{Deserialize, Serialize};

pub const ARENA_HALF_EXTENT: f32 = 60.0;
pub const PLAYER_RADIUS: f32 = 0.42;
pub const PLAYER_HEIGHT: f32 = 1.80;
pub const PLAYER_WALK_SPEED: f32 = 5.8;
pub const PLAYER_SPRINT_SPEED: f32 = 9.2;
pub const PLAYER_AIM_SPEED: f32 = 3.8;
pub const PLAYER_JUMP_VELOCITY: f32 = 7.4;
pub const PLAYER_GRAVITY: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraphicsQuality {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharacterMotionState {
    Idle,
    Walk,
    Run,
    Sprint,
    Jump,
    Fall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructureKind {
    PerimeterWall,
    Warehouse,
    TownBuilding,
    CoverWall,
    Crate,
    HillPlatform,
    TreeTrunk,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ArenaBoxCollider {
    pub center: [f32; 3],
    pub half_extents: [f32; 3],
    pub kind: StructureKind,
}

impl ArenaBoxCollider {
    pub const fn new(center: [f32; 3], half_extents: [f32; 3], kind: StructureKind) -> Self {
        Self {
            center,
            half_extents,
            kind,
        }
    }

    pub fn min(&self) -> [f32; 3] {
        [
            self.center[0] - self.half_extents[0],
            self.center[1] - self.half_extents[1],
            self.center[2] - self.half_extents[2],
        ]
    }

    pub fn max(&self) -> [f32; 3] {
        [
            self.center[0] + self.half_extents[0],
            self.center[1] + self.half_extents[1],
            self.center[2] + self.half_extents[2],
        ]
    }
}

/// Returns the deterministic static layout of the "Campus Sector 01" arena.
/// Used by the Bevy 3D client for rendering/collision and ready for authoritative server validation.
pub fn campus_arena_boxes() -> Vec<ArenaBoxCollider> {
    let mut boxes = Vec::new();

    // 4 perimeter boundary walls (60m x 60m playable half-extent -> 120m x 120m arena)
    let wall_h = 4.0;
    let wall_t = 1.0;
    let span = ARENA_HALF_EXTENT + wall_t;
    boxes.push(ArenaBoxCollider::new([0.0, wall_h, -span], [span, wall_h, wall_t], StructureKind::PerimeterWall));
    boxes.push(ArenaBoxCollider::new([0.0, wall_h, span], [span, wall_h, wall_t], StructureKind::PerimeterWall));
    boxes.push(ArenaBoxCollider::new([-span, wall_h, 0.0], [wall_t, wall_h, span], StructureKind::PerimeterWall));
    boxes.push(ArenaBoxCollider::new([span, wall_h, 0.0], [wall_t, wall_h, span], StructureKind::PerimeterWall));

    // North-West Warehouse (openable/walk-through hangar with corner walls & roof)
    // Back wall
    boxes.push(ArenaBoxCollider::new([-26.0, 3.2, -34.0], [10.0, 3.2, 0.6], StructureKind::Warehouse));
    // Left & right warehouse walls
    boxes.push(ArenaBoxCollider::new([-36.0, 3.2, -25.0], [0.6, 3.2, 9.0], StructureKind::Warehouse));
    boxes.push(ArenaBoxCollider::new([-16.0, 3.2, -25.0], [0.6, 3.2, 9.0], StructureKind::Warehouse));
    // Front split walls leaving a 6m central doorway
    boxes.push(ArenaBoxCollider::new([-32.0, 3.2, -16.0], [4.0, 3.2, 0.6], StructureKind::Warehouse));
    boxes.push(ArenaBoxCollider::new([-20.0, 3.2, -16.0], [4.0, 3.2, 0.6], StructureKind::Warehouse));
    // Warehouse roof
    boxes.push(ArenaBoxCollider::new([-26.0, 6.7, -25.0], [10.6, 0.35, 9.6], StructureKind::Warehouse));
    // Warehouse interior crates
    boxes.push(ArenaBoxCollider::new([-30.0, 1.0, -25.0], [1.4, 1.0, 1.4], StructureKind::Crate));
    boxes.push(ArenaBoxCollider::new([-22.0, 1.25, -28.0], [1.5, 1.25, 1.5], StructureKind::Crate));

    // East Small Town cluster (3 multi-color urban buildings)
    boxes.push(ArenaBoxCollider::new([26.0, 3.5, -22.0], [5.5, 3.5, 5.0], StructureKind::TownBuilding));
    boxes.push(ArenaBoxCollider::new([34.0, 4.5, 4.0], [5.0, 4.5, 6.5], StructureKind::TownBuilding));
    boxes.push(ArenaBoxCollider::new([22.0, 3.0, 24.0], [6.0, 3.0, 4.5], StructureKind::TownBuilding));

    // South-West elevated hill terraces (walkable stepped platforms)
    boxes.push(ArenaBoxCollider::new([-28.0, 0.6, 26.0], [11.0, 0.6, 11.0], StructureKind::HillPlatform));
    boxes.push(ArenaBoxCollider::new([-30.0, 1.5, 28.0], [6.5, 0.5, 6.5], StructureKind::HillPlatform));

    // Central plaza tactical cover walls & crates
    boxes.push(ArenaBoxCollider::new([-6.5, 1.1, -6.5], [3.2, 1.1, 0.55], StructureKind::CoverWall));
    boxes.push(ArenaBoxCollider::new([6.5, 1.1, 6.5], [3.2, 1.1, 0.55], StructureKind::CoverWall));
    boxes.push(ArenaBoxCollider::new([7.0, 1.1, -7.0], [0.55, 1.1, 3.2], StructureKind::CoverWall));
    boxes.push(ArenaBoxCollider::new([-7.0, 1.1, 7.0], [0.55, 1.1, 3.2], StructureKind::CoverWall));
    boxes.push(ArenaBoxCollider::new([0.0, 0.85, 0.0], [1.5, 0.85, 1.5], StructureKind::Crate));
    boxes.push(ArenaBoxCollider::new([12.0, 0.9, -18.0], [1.2, 0.9, 1.2], StructureKind::Crate));
    boxes.push(ArenaBoxCollider::new([-14.0, 0.9, 15.0], [1.3, 0.9, 1.3], StructureKind::Crate));

    // Roadside cover barriers
    boxes.push(ArenaBoxCollider::new([-12.0, 0.75, -2.5], [1.8, 0.75, 0.5], StructureKind::CoverWall));
    boxes.push(ArenaBoxCollider::new([14.0, 0.75, 2.5], [1.8, 0.75, 0.5], StructureKind::CoverWall));

    // Tree trunks around the perimeter & park quadrants
    let tree_positions = [
        [-45.0, -44.0],
        [-44.0, 8.0],
        [-46.0, 42.0],
        [10.0, -45.0],
        [44.0, -42.0],
        [46.0, -8.0],
        [44.0, 38.0],
        [6.0, 44.0],
        [-18.0, -45.0],
        [14.0, 14.0],
    ];
    for [x, z] in tree_positions {
        boxes.push(ArenaBoxCollider::new([x, 2.0, z], [0.55, 2.0, 0.55], StructureKind::TreeTrunk));
    }

    boxes
}

pub fn player_spawn_points() -> [[f32; 3]; 8] {
    [
        [0.0, 1.2, 16.0],
        [-26.0, 1.2, -22.0],
        [16.0, 1.2, -16.0],
        [-16.0, 1.2, -16.0],
        [18.0, 1.2, 16.0],
        [-28.0, 2.6, 28.0],
        [0.0, 1.2, -32.0],
        [38.0, 1.2, -12.0],
    ]
}

pub fn weapon_spawn_points() -> [[f32; 3]; 4] {
    [
        [0.0, 1.8, 0.0],
        [-26.0, 0.9, -24.0],
        [20.0, 0.9, -10.0],
        [-28.0, 2.3, 28.0],
    ]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MovementStepInput {
    pub move_x: f32,
    pub move_y: f32,
    pub yaw: f32,
    pub sprint: bool,
    pub aim: bool,
    pub jump: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MovementStepState {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub grounded: bool,
    pub motion_state: CharacterMotionState,
}

/// Deterministic shared character physics step used by both Bevy client prediction
/// and the 20Hz authoritative multiplayer server.
pub fn step_player_movement(
    state: &mut MovementStepState,
    input: MovementStepInput,
    dt: f32,
    boxes: &[ArenaBoxCollider],
) {
    let dt = dt.clamp(0.0, 0.1);
    let mut mx = if input.move_x.is_finite() {
        input.move_x.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let mut my = if input.move_y.is_finite() {
        input.move_y.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let len_sq = mx * mx + my * my;
    if len_sq > 1.0 {
        let inv = 1.0 / len_sq.sqrt();
        mx *= inv;
        my *= inv;
    }

    let sprinting = input.sprint && !input.aim && my > 0.1;
    let speed = if input.aim {
        PLAYER_AIM_SPEED
    } else if sprinting {
        PLAYER_SPRINT_SPEED
    } else {
        PLAYER_WALK_SPEED
    };

    let yaw = if input.yaw.is_finite() { input.yaw } else { 0.0 };
    let sin_y = yaw.sin();
    let cos_y = yaw.cos();
    let wish_x = (-sin_y) * my + cos_y * mx;
    let wish_z = (-cos_y) * my + (-sin_y) * mx;

    state.vel[0] = wish_x * speed;
    state.vel[2] = wish_z * speed;

    if input.jump && state.grounded {
        state.vel[1] = PLAYER_JUMP_VELOCITY;
        state.grounded = false;
    }

    state.vel[1] -= PLAYER_GRAVITY * dt;

    let mut pos = state.pos;
    pos[0] += state.vel[0] * dt;
    resolve_horizontal_aabb(&mut pos, boxes);

    pos[2] += state.vel[2] * dt;
    resolve_horizontal_aabb(&mut pos, boxes);

    pos[1] += state.vel[1] * dt;
    let mut grounded = false;
    let mut support_y = 0.0f32;

    for b in boxes {
        let min = b.min();
        let max = b.max();
        let overlap_xz = pos[0] + PLAYER_RADIUS > min[0]
            && pos[0] - PLAYER_RADIUS < max[0]
            && pos[2] + PLAYER_RADIUS > min[2]
            && pos[2] - PLAYER_RADIUS < max[2];
        if !overlap_xz {
            continue;
        }
        if state.vel[1] <= 0.0 && pos[1] <= max[1] && pos[1] >= max[1] - 0.65 {
            support_y = support_y.max(max[1]);
            grounded = true;
        } else if state.vel[1] > 0.0 && pos[1] + PLAYER_HEIGHT > min[1] && pos[1] < min[1] {
            pos[1] = min[1] - PLAYER_HEIGHT;
            state.vel[1] = 0.0;
        }
    }

    if pos[1] <= support_y {
        pos[1] = support_y;
        state.vel[1] = 0.0;
        grounded = true;
    }

    pos[0] = pos[0].clamp(-ARENA_HALF_EXTENT + 0.6, ARENA_HALF_EXTENT - 0.6);
    pos[2] = pos[2].clamp(-ARENA_HALF_EXTENT + 0.6, ARENA_HALF_EXTENT - 0.6);

    state.pos = pos;
    state.grounded = grounded;

    let horiz_speed = (state.vel[0] * state.vel[0] + state.vel[2] * state.vel[2]).sqrt();
    state.motion_state = if !grounded {
        if state.vel[1] > 0.4 {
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

pub fn resolve_horizontal_aabb(pos: &mut [f32; 3], boxes: &[ArenaBoxCollider]) {
    let step_tolerance = 0.55;
    for b in boxes {
        let min = b.min();
        let max = b.max();

        if pos[1] + step_tolerance >= max[1] && pos[1] <= max[1] + 0.05 {
            continue;
        }
        if pos[1] + PLAYER_HEIGHT <= min[1] || pos[1] >= max[1] {
            continue;
        }

        let closest_x = pos[0].clamp(min[0], max[0]);
        let closest_z = pos[2].clamp(min[2], max[2]);
        let dx = pos[0] - closest_x;
        let dz = pos[2] - closest_z;
        let dist_sq = dx * dx + dz * dz;

        if dist_sq < PLAYER_RADIUS * PLAYER_RADIUS {
            let dist = dist_sq.sqrt();
            if dist > 0.0001 {
                let push = PLAYER_RADIUS - dist;
                pos[0] += (dx / dist) * push;
                pos[2] += (dz / dist) * push;
            } else {
                let pen_left = (pos[0] - min[0]).abs();
                let pen_right = (max[0] - pos[0]).abs();
                let pen_back = (pos[2] - min[2]).abs();
                let pen_front = (max[2] - pos[2]).abs();
                let m = pen_left.min(pen_right).min(pen_back).min(pen_front);
                if m == pen_left {
                    pos[0] = min[0] - PLAYER_RADIUS;
                } else if m == pen_right {
                    pos[0] = max[0] + PLAYER_RADIUS;
                } else if m == pen_back {
                    pos[2] = min[2] - PLAYER_RADIUS;
                } else {
                    pos[2] = max[2] + PLAYER_RADIUS;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_movement_blocks_walls_and_supports_jump() {
        let boxes = campus_arena_boxes();
        let mut st = MovementStepState {
            pos: [0.0, 0.0, 3.0],
            vel: [0.0, 0.0, 0.0],
            grounded: true,
            motion_state: CharacterMotionState::Idle,
        };
        // Central crate at (0, 0.85, 0) half_extents (1.5, 0.85, 1.5) -> z max is 1.5
        for _ in 0..30 {
            step_player_movement(
                &mut st,
                MovementStepInput {
                    move_x: 0.0,
                    move_y: 1.0,
                    yaw: 0.0,
                    sprint: true,
                    aim: false,
                    jump: false,
                },
                0.05,
                &boxes,
            );
        }
        assert!(st.pos[2] >= 1.5 + PLAYER_RADIUS - 0.05);

        // Jump moves player upward
        step_player_movement(
            &mut st,
            MovementStepInput {
                move_x: 0.0,
                move_y: 0.0,
                yaw: 0.0,
                sprint: false,
                aim: false,
                jump: true,
            },
            0.05,
            &boxes,
        );
        assert!(!st.grounded);
        assert!(st.pos[1] > 0.1);
    }
}
