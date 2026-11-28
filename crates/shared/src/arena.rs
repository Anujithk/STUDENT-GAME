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
