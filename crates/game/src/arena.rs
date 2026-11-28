use bevy::prelude::*;
use sba_shared::{
    ARENA_HALF_EXTENT, GraphicsQuality, StructureKind, campus_arena_boxes, player_spawn_points,
    weapon_spawn_points,
};

#[derive(Resource)]
pub struct ArenaColliders {
    pub boxes: Vec<sba_shared::ArenaBoxCollider>,
}

#[derive(Resource)]
pub struct GraphicsSettings {
    pub quality: GraphicsQuality,
    pub sensitivity: f32,
}

impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            quality: GraphicsQuality::Medium,
            sensitivity: 1.0,
        }
    }
}

#[derive(Component)]
pub struct ArenaSunLight;

#[derive(Component)]
pub struct ArenaFillLight;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ArenaColliders {
            boxes: campus_arena_boxes(),
        })
        .init_resource::<GraphicsSettings>()
        .add_systems(Startup, setup_arena)
        .add_systems(Update, apply_graphics_quality);
    }
}

fn setup_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    colliders: Res<ArenaColliders>,
) {
    ambient.color = Color::srgb(0.62, 0.72, 0.88);
    ambient.brightness = 280.0;

    // Main directional sunlight
    commands.spawn((
        DirectionalLight {
            illuminance: 14_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(36.0, 58.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
        ArenaSunLight,
    ));

    // Warehouse interior tactical fill light
    commands.spawn((
        PointLight {
            intensity: 90_000.0,
            range: 34.0,
            shadow_maps_enabled: false,
            color: Color::srgb(0.45, 0.85, 1.0),
            ..default()
        },
        Transform::from_xyz(-26.0, 5.4, -25.0),
        ArenaFillLight,
    ));

    // Base ground terrain
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.14, 0.18),
        perceptual_roughness: 0.92,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(126.0, 126.0))),
        MeshMaterial3d(ground_mat),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Asphalt cross-roads
    let road_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.07, 0.09),
        perceptual_roughness: 0.85,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(ARENA_HALF_EXTENT * 2.0, 0.04, 8.0))),
        MeshMaterial3d(road_mat.clone()),
        Transform::from_xyz(0.0, 0.02, 0.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(8.0, 0.04, ARENA_HALF_EXTENT * 2.0))),
        MeshMaterial3d(road_mat),
        Transform::from_xyz(0.0, 0.02, 0.0),
    ));

    // Neon road lane dashes
    let lane_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.0, 0.83, 1.0),
        emissive: LinearRgba::new(0.0, 1.1, 1.5, 1.0),
        ..default()
    });
    for i in -5..=5 {
        if i == 0 {
            continue;
        }
        let offset = i as f32 * 10.0;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.2, 0.05, 0.25))),
            MeshMaterial3d(lane_mat.clone()),
            Transform::from_xyz(offset, 0.03, 0.0),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.25, 0.05, 3.2))),
            MeshMaterial3d(lane_mat.clone()),
            Transform::from_xyz(0.0, 0.03, offset),
        ));
    }

    // Grass park accent pads
    let grass_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.26, 0.17),
        perceptual_roughness: 0.95,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(26.0, 0.03, 26.0))),
        MeshMaterial3d(grass_mat.clone()),
        Transform::from_xyz(-28.0, 0.015, 26.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(22.0, 0.03, 22.0))),
        MeshMaterial3d(grass_mat),
        Transform::from_xyz(36.0, 0.015, -36.0),
    ));

    // Shared materials for structures
    let perimeter_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.17, 0.22),
        perceptual_roughness: 0.8,
        ..default()
    });
    let warehouse_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.28, 0.34),
        metallic: 0.35,
        perceptual_roughness: 0.55,
        ..default()
    });
    let town_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.29, 0.25),
        perceptual_roughness: 0.82,
        ..default()
    });
    let cover_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.25, 0.31),
        perceptual_roughness: 0.7,
        ..default()
    });
    let crate_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.38, 0.12),
        perceptual_roughness: 0.65,
        ..default()
    });
    let hill_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.17, 0.30, 0.20),
        perceptual_roughness: 0.92,
        ..default()
    });
    let trunk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.27, 0.18, 0.11),
        perceptual_roughness: 0.95,
        ..default()
    });
    let foliage_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.42, 0.24),
        perceptual_roughness: 0.85,
        ..default()
    });

    for b in &colliders.boxes {
        let size = Vec3::new(
            b.half_extents[0] * 2.0,
            b.half_extents[1] * 2.0,
            b.half_extents[2] * 2.0,
        );
        let pos = Vec3::from_array(b.center);
        let mat = match b.kind {
            StructureKind::PerimeterWall => perimeter_mat.clone(),
            StructureKind::Warehouse => warehouse_mat.clone(),
            StructureKind::TownBuilding => town_mat.clone(),
            StructureKind::CoverWall => cover_mat.clone(),
            StructureKind::Crate => crate_mat.clone(),
            StructureKind::HillPlatform => hill_mat.clone(),
            StructureKind::TreeTrunk => trunk_mat.clone(),
        };

        commands.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(mat),
            Transform::from_translation(pos),
        ));

        if b.kind == StructureKind::TreeTrunk {
            commands.spawn((
                Mesh3d(meshes.add(Sphere::new(2.2))),
                MeshMaterial3d(foliage_mat.clone()),
                Transform::from_xyz(pos.x, pos.y + 2.7, pos.z),
            ));
        }
    }

    // Glowing weapon pickup pads
    let weapon_pad_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.0, 1.0, 0.62),
        emissive: LinearRgba::new(0.0, 1.4, 0.85, 1.0),
        ..default()
    });
    for wp in weapon_spawn_points() {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(1.1, 0.12))),
            MeshMaterial3d(weapon_pad_mat.clone()),
            Transform::from_xyz(wp[0], wp[1] - 0.8, wp[2]),
        ));
    }

    // Player spawn pads
    let spawn_pad_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.0, 0.83, 1.0),
        emissive: LinearRgba::new(0.0, 0.7, 1.1, 1.0),
        ..default()
    });
    for sp in player_spawn_points() {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.9, 0.08))),
            MeshMaterial3d(spawn_pad_mat.clone()),
            Transform::from_xyz(sp[0], 0.05, sp[2]),
        ));
    }
}

fn apply_graphics_quality(
    settings: Res<GraphicsSettings>,
    mut sun_q: Query<&mut DirectionalLight, With<ArenaSunLight>>,
    mut fill_q: Query<&mut PointLight, With<ArenaFillLight>>,
) {
    if !settings.is_changed() {
        return;
    }

    for mut sun in &mut sun_q {
        sun.shadow_maps_enabled = !matches!(settings.quality, GraphicsQuality::Low);
        sun.illuminance = match settings.quality {
            GraphicsQuality::Low => 11_000.0,
            GraphicsQuality::Medium => 14_000.0,
            GraphicsQuality::High => 16_500.0,
        };
    }

    for mut fill in &mut fill_q {
        fill.intensity = match settings.quality {
            GraphicsQuality::Low => 0.0,
            GraphicsQuality::Medium => 90_000.0,
            GraphicsQuality::High => 120_000.0,
        };
    }
}
