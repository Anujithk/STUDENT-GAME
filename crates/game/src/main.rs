mod arena;
mod audio;
mod camera;
mod character;
mod combat;
mod hud;
mod net;

use arena::ArenaPlugin;
use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};
use camera::CameraPlugin;
use character::CharacterPlugin;
use combat::CombatPlugin;
use hud::HudPlugin;
use net::MultiplayerPlugin;

fn main() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();

    let window_plugin = WindowPlugin {
        primary_window: Some(Window {
            title: "Student Battle Arena — 3D Campus Battlefield".into(),
            resolution: WindowResolution::new(1280, 720),
            present_mode: PresentMode::AutoVsync,
            #[cfg(target_arch = "wasm32")]
            canvas: Some("#sba-game-canvas".into()),
            #[cfg(target_arch = "wasm32")]
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    };

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.04, 0.06, 0.10)))
        .add_plugins(DefaultPlugins.set(window_plugin))
        .add_plugins((
            ArenaPlugin,
            CharacterPlugin,
            CameraPlugin,
            CombatPlugin,
            MultiplayerPlugin,
            HudPlugin,
        ))
        .run();
}
