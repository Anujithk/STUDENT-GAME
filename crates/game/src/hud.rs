use bevy::{picking::events::PointerPress, prelude::*};
use sba_shared::GraphicsQuality;

use crate::{
    arena::GraphicsSettings,
    character::{CursorLockState, Player, VirtualInput},
};

#[derive(Component)]
struct StatusHudText;

#[derive(Component)]
struct WeaponHudText;

#[derive(Component)]
struct PauseOverlay;

#[derive(Component)]
struct MobileHudRoot;

#[derive(Component, Clone, Copy)]
enum HudAction {
    TogglePause,
    ToggleMobileHud,
    SetQuality(GraphicsQuality),
    Jump,
    ToggleSprint,
    ToggleAim,
    Fire,
    SwitchWeapon(usize),
}

#[derive(Component)]
struct TouchLookZone;

#[derive(Component)]
struct TouchJoystickZone;

#[derive(Resource, Default)]
struct TouchDragState {
    look_touch_id: Option<u64>,
    last_look_pos: Vec2,
    move_touch_id: Option<u64>,
    move_origin: Vec2,
}

const WEAPONS: [&str; 4] = [
    "[1] Assault Rifle  30/120",
    "[2] Shotgun         8/32",
    "[3] Submachine Gun 35/140",
    "[4] Sniper Rifle    5/20",
];

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchDragState>()
            .add_systems(Startup, setup_hud)
            .add_systems(
                Update,
                (
                    sync_browser_settings,
                    sync_hud_visibility,
                    handle_touch_controls,
                    update_hud_text,
                ),
            );
    }
}

fn setup_hud(mut commands: Commands, window_q: Query<&Window>, mut lock_state: ResMut<CursorLockState>) {
    let is_touch_viewport = window_q
        .single()
        .map(|w| w.width() < 900.0)
        .unwrap_or(false);
    lock_state.show_mobile_hud = is_touch_viewport;

    // Crosshair
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            width: Val::Px(10.0),
            height: Val::Px(10.0),
            margin: UiRect {
                left: Val::Px(-5.0),
                top: Val::Px(-5.0),
                ..default()
            },
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.0, 0.92, 1.0, 0.9)),
        BackgroundColor(Color::srgba(0.0, 1.0, 0.62, 0.25)),
    ));

    // Top-left status bar
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(14.0),
                top: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                row_gap: Val::Px(4.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.80)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("CAMPUS SECTOR 01"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.0, 0.83, 1.0)),
                StatusHudText,
            ));
        });

    // Top-right quick controls (Mobile HUD toggle & Pause)
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(14.0),
            top: Val::Px(14.0),
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            spawn_hud_btn(
                row,
                "Touch HUD",
                Color::srgba(0.07, 0.12, 0.20, 0.85),
                HudAction::ToggleMobileHud,
            );
            spawn_hud_btn(
                row,
                "Menu (Esc)",
                Color::srgba(0.18, 0.10, 0.06, 0.85),
                HudAction::TogglePause,
            );
        });

    // Bottom-right Weapon HUD
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(14.0),
                bottom: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.84)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new(WEAPONS[0]),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.0, 1.0, 0.62)),
                WeaponHudText,
            ));
            panel
                .spawn(Node {
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    for idx in 0..4 {
                        spawn_hud_btn(
                            row,
                            &format!("{}", idx + 1),
                            Color::srgba(0.10, 0.14, 0.22, 0.9),
                            HudAction::SwitchWeapon(idx),
                        );
                    }
                });
        });

    // Mobile Touch Controls Layer
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(64.0),
                bottom: Val::Px(0.0),
                display: if is_touch_viewport {
                    Display::Flex
                } else {
                    Display::None
                },
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                padding: UiRect::all(Val::Px(18.0)),
                ..default()
            },
            MobileHudRoot,
        ))
        .with_children(|layer| {
            // Left virtual joystick pad
            layer
                .spawn((
                    Node {
                        width: Val::Px(130.0),
                        height: Val::Px(130.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(0.0, 0.83, 1.0, 0.55)),
                    BackgroundColor(Color::srgba(0.05, 0.09, 0.16, 0.45)),
                    TouchJoystickZone,
                ))
                .with_children(|joy| {
                    joy.spawn((
                        Text::new("MOVE"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.0, 0.83, 1.0)),
                    ));
                });

            // Right camera look zone + action buttons
            layer
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn((
                            Node {
                                width: Val::Px(170.0),
                                height: Val::Px(120.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.2)),
                            BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.3)),
                            TouchLookZone,
                        ))
                        .with_children(|look| {
                            look.spawn((
                                Text::new("DRAG TO LOOK"),
                                TextFont {
                                    font_size: FontSize::Px(11.0),
                                    ..default()
                                },
                                TextColor(Color::srgba(0.8, 0.9, 1.0, 0.75)),
                            ));
                        });

                    right
                        .spawn(Node {
                            column_gap: Val::Px(8.0),
                            margin: UiRect::bottom(Val::Px(64.0)),
                            ..default()
                        })
                        .with_children(|btns| {
                            spawn_hud_btn(
                                btns,
                                "JUMP",
                                Color::srgba(0.0, 0.45, 0.65, 0.85),
                                HudAction::Jump,
                            );
                            spawn_hud_btn(
                                btns,
                                "SPRINT",
                                Color::srgba(0.0, 0.55, 0.35, 0.85),
                                HudAction::ToggleSprint,
                            );
                            spawn_hud_btn(
                                btns,
                                "AIM",
                                Color::srgba(0.45, 0.30, 0.08, 0.85),
                                HudAction::ToggleAim,
                            );
                            spawn_hud_btn(
                                btns,
                                "FIRE",
                                Color::srgba(0.75, 0.22, 0.12, 0.90),
                                HudAction::Fire,
                            );
                        });
                });
        });

    // Pause / Settings Modal
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(320.0),
                margin: UiRect {
                    left: Val::Px(-160.0),
                    top: Val::Px(-120.0),
                    ..default()
                },
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                display: Display::None,
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.0, 0.83, 1.0, 0.45)),
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.95)),
            PauseOverlay,
        ))
        .with_children(|modal| {
            modal.spawn((
                Text::new("ARENA PAUSE MENU"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(0.0, 0.83, 1.0)),
            ));
            modal.spawn((
                Text::new("Graphics Preset:"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            modal
                .spawn(Node {
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_hud_btn(
                        row,
                        "LOW",
                        Color::srgba(0.15, 0.20, 0.28, 0.9),
                        HudAction::SetQuality(GraphicsQuality::Low),
                    );
                    spawn_hud_btn(
                        row,
                        "MED",
                        Color::srgba(0.15, 0.20, 0.28, 0.9),
                        HudAction::SetQuality(GraphicsQuality::Medium),
                    );
                    spawn_hud_btn(
                        row,
                        "HIGH",
                        Color::srgba(0.15, 0.20, 0.28, 0.9),
                        HudAction::SetQuality(GraphicsQuality::High),
                    );
                });
            spawn_hud_btn(
                modal,
                "Resume Arena",
                Color::srgba(0.0, 0.65, 0.45, 0.95),
                HudAction::TogglePause,
            );
        });
}

fn spawn_hud_btn(parent: &mut ChildSpawnerCommands, label: &str, bg: Color, action: HudAction) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(bg),
            action,
        ))
        .observe(on_hud_button_press)
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn on_hud_button_press(
    mut trigger: On<PointerPress>,
    actions: Query<&HudAction>,
    mut lock_state: ResMut<CursorLockState>,
    mut settings: ResMut<GraphicsSettings>,
    mut v_input: ResMut<VirtualInput>,
    mut player_q: Query<&mut Player>,
) {
    let Ok(action) = actions.get(trigger.entity) else {
        return;
    };
    trigger.propagate(false);
    match *action {
        HudAction::TogglePause => {
            lock_state.paused = !lock_state.paused;
        }
        HudAction::ToggleMobileHud => {
            lock_state.show_mobile_hud = !lock_state.show_mobile_hud;
        }
        HudAction::SetQuality(q) => {
            settings.quality = q;
        }
        HudAction::Jump => {
            v_input.jump_pressed = true;
        }
        HudAction::ToggleSprint => {
            v_input.sprint_active = !v_input.sprint_active;
        }
        HudAction::ToggleAim => {
            v_input.aim_active = !v_input.aim_active;
        }
        HudAction::Fire => {
            v_input.fire_pressed = true;
        }
        HudAction::SwitchWeapon(idx) => {
            if let Ok(mut player) = player_q.single_mut() {
                player.active_weapon = idx;
            }
        }
    }
}

fn sync_hud_visibility(
    lock_state: Res<CursorLockState>,
    mut mobile_q: Query<&mut Node, (With<MobileHudRoot>, Without<PauseOverlay>)>,
    mut pause_q: Query<&mut Node, (With<PauseOverlay>, Without<MobileHudRoot>)>,
) {
    if !lock_state.is_changed() {
        return;
    }
    if let Ok(mut node) = mobile_q.single_mut() {
        node.display = if lock_state.show_mobile_hud {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut pause_node) = pause_q.single_mut() {
        pause_node.display = if lock_state.paused {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn sync_browser_settings(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<GraphicsSettings>) {
    if keys.just_pressed(KeyCode::F1) {
        settings.quality = GraphicsQuality::Low;
    } else if keys.just_pressed(KeyCode::F2) {
        settings.quality = GraphicsQuality::Medium;
    } else if keys.just_pressed(KeyCode::F3) {
        settings.quality = GraphicsQuality::High;
    }

    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            if let Ok(Some(q)) = storage.get_item("sba_graphics_quality") {
                let parsed = match q.as_str() {
                    "low" => GraphicsQuality::Low,
                    "high" => GraphicsQuality::High,
                    _ => GraphicsQuality::Medium,
                };
                if parsed != settings.quality {
                    settings.quality = parsed;
                }
            }
            if let Ok(Some(s)) = storage.get_item("sba_sensitivity") {
                if let Ok(val) = s.parse::<f32>() {
                    if (val - settings.sensitivity).abs() > 0.01 {
                        settings.sensitivity = val.clamp(0.2, 3.0);
                    }
                }
            }
        }
    }
}

fn handle_touch_controls(
    touches: Res<Touches>,
    window_q: Query<&Window>,
    mut drag: ResMut<TouchDragState>,
    mut v_input: ResMut<VirtualInput>,
    lock_state: Res<CursorLockState>,
) {
    if !lock_state.show_mobile_hud && touches.iter().next().is_none() {
        return;
    }

    let width = window_q.single().map(|w| w.width()).unwrap_or(1280.0);
    let half_w = width * 0.5;

    for touch in touches.iter_just_pressed() {
        let pos = touch.position();
        if pos.x < half_w && drag.move_touch_id.is_none() {
            drag.move_touch_id = Some(touch.id());
            drag.move_origin = pos;
        } else if pos.x >= half_w && drag.look_touch_id.is_none() {
            drag.look_touch_id = Some(touch.id());
            drag.last_look_pos = pos;
        }
    }

    for touch in touches.iter() {
        let pos = touch.position();
        if Some(touch.id()) == drag.move_touch_id {
            let delta = pos - drag.move_origin;
            let max_r = 52.0;
            let norm = (delta / max_r).clamp_length_max(1.0);
            v_input.move_axis = Vec2::new(norm.x, -norm.y);
        }
        if Some(touch.id()) == drag.look_touch_id {
            let d = pos - drag.last_look_pos;
            drag.last_look_pos = pos;
            v_input.look_delta += d;
        }
    }

    for touch in touches.iter_just_released() {
        if Some(touch.id()) == drag.move_touch_id {
            drag.move_touch_id = None;
            v_input.move_axis = Vec2::ZERO;
        }
        if Some(touch.id()) == drag.look_touch_id {
            drag.look_touch_id = None;
        }
    }
}

fn update_hud_text(
    player_q: Query<(&Player, &Transform)>,
    settings: Res<GraphicsSettings>,
    lock_state: Res<CursorLockState>,
    mut status_q: Query<&mut Text, (With<StatusHudText>, Without<WeaponHudText>)>,
    mut weapon_q: Query<&mut Text, (With<WeaponHudText>, Without<StatusHudText>)>,
) {
    let Ok((player, tf)) = player_q.single() else {
        return;
    };

    if let Ok(mut status) = status_q.single_mut() {
        let lock_hint = if lock_state.locked {
            "Cursor Locked (Esc to Pause)"
        } else {
            "Click Arena to Look • WASD Move"
        };
        status.0 = format!(
            "CAMPUS SECTOR 01 | {:?} | {:?} | ({:.1}, {:.1}, {:.1})\n{}",
            player.motion_state,
            settings.quality,
            tf.translation.x,
            tf.translation.y,
            tf.translation.z,
            lock_hint
        );
    }

    if let Ok(mut weapon) = weapon_q.single_mut() {
        weapon.0 = WEAPONS[player.active_weapon.min(WEAPONS.len() - 1)].to_string();
    }
}
