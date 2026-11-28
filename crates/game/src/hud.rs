use bevy::{
    picking::events::{PointerPress, PointerRelease},
    prelude::*,
};
use sba_shared::{GraphicsQuality, MatchState, WeaponId};

use crate::{
    arena::GraphicsSettings,
    camera::CameraRecoil,
    character::{CursorLockState, Player, VirtualInput},
    combat::HitIndicatorState,
    net::NetSession,
};

#[derive(Component)]
struct StatusHudText;

#[derive(Component)]
struct WeaponHudText;

#[derive(Component)]
struct HealthHudText;

#[derive(Component)]
struct HealthBarFill;

#[derive(Component)]
struct DamageVignette;

#[derive(Component)]
struct HitmarkerBox;

#[derive(Component)]
struct CombatBannerBox;

#[derive(Component)]
struct CombatBannerText;

#[derive(Component)]
struct CrosshairTick {
    dir: Vec2,
}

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
    Reload,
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

fn setup_hud(
    mut commands: Commands,
    window_q: Query<&Window>,
    mut lock_state: ResMut<CursorLockState>,
) {
    let is_touch_viewport = window_q
        .single()
        .map(|w| w.width() < 900.0)
        .unwrap_or(false);
    lock_state.show_mobile_hud = is_touch_viewport;

    // Damage flash screen border vignette
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            border: UiRect::all(Val::Px(14.0)),
            display: Display::None,
            ..default()
        },
        BorderColor::all(Color::srgba(1.0, 0.14, 0.12, 0.72)),
        BackgroundColor(Color::srgba(0.65, 0.0, 0.0, 0.16)),
        DamageVignette,
    ));

    // Dynamic 4-prong crosshair ticks
    let tick_color = BackgroundColor(Color::srgba(0.0, 0.94, 1.0, 0.92));
    for (dir, w, h) in [
        (Vec2::new(0.0, -1.0), 2.0, 10.0),
        (Vec2::new(0.0, 1.0), 2.0, 10.0),
        (Vec2::new(-1.0, 0.0), 10.0, 2.0),
        (Vec2::new(1.0, 0.0), 10.0, 2.0),
    ] {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(w),
                height: Val::Px(h),
                margin: UiRect {
                    left: Val::Px(-w * 0.5 + dir.x * 12.0),
                    top: Val::Px(-h * 0.5 + dir.y * 12.0),
                    ..default()
                },
                ..default()
            },
            tick_color,
            CrosshairTick { dir },
        ));
    }

    // Center Hitmarker box (flashes white or crimson-gold on hit/headshot)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            width: Val::Px(24.0),
            height: Val::Px(24.0),
            margin: UiRect {
                left: Val::Px(-12.0),
                top: Val::Px(-12.0),
                ..default()
            },
            border: UiRect::all(Val::Px(2.5)),
            display: Display::None,
            ..default()
        },
        BorderColor::all(Color::WHITE),
        BackgroundColor(Color::NONE),
        HitmarkerBox,
    ));

    // Center-top Combat / Elimination / Pickup Banner
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Px(64.0),
                width: Val::Px(420.0),
                margin: UiRect::left(Val::Px(-210.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.07, 0.12, 0.85)),
            CombatBannerBox,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.0, 1.0, 0.62)),
                CombatBannerText,
            ));
        });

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
                    font_size: FontSize::Px(12.0),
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

    // Bottom-left 100 HP Health & Score HUD
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(14.0),
                bottom: Val::Px(14.0),
                width: Val::Px(230.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.84)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("HP 100/100 | K 0 | PTS 0"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                HealthHudText,
            ));
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                ))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.0, 1.0, 0.62)),
                        HealthBarFill,
                    ));
                });
        });

    // Bottom-right Weapon & Ammo HUD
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
                Text::new("AR-24 • Assault Rifle\nAMMO 30 / 120"),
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
                    for (idx, w) in WeaponId::ALL.iter().enumerate() {
                        spawn_hud_btn(
                            row,
                            &format!("[{}] {}", idx + 1, w.spec().short_code),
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
            layer
                .spawn((
                    Node {
                        width: Val::Px(130.0),
                        height: Val::Px(130.0),
                        margin: UiRect::bottom(Val::Px(56.0)),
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
                                height: Val::Px(110.0),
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
                            column_gap: Val::Px(6.0),
                            margin: UiRect::bottom(Val::Px(74.0)),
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
                                "RELOAD",
                                Color::srgba(0.25, 0.28, 0.45, 0.90),
                                HudAction::Reload,
                            );
                            spawn_hud_btn(
                                btns,
                                "FIRE",
                                Color::srgba(0.75, 0.22, 0.12, 0.92),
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
        .observe(on_hud_button_release)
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
            v_input.fire_held = true;
        }
        HudAction::Reload => {
            v_input.reload_pressed = true;
        }
        HudAction::SwitchWeapon(idx) => {
            if let Ok(mut player) = player_q.single_mut() {
                player.loadout.switch_to(idx);
            }
        }
    }
}

fn on_hud_button_release(
    trigger: On<PointerRelease>,
    actions: Query<&HudAction>,
    mut v_input: ResMut<VirtualInput>,
) {
    if let Ok(HudAction::Fire) = actions.get(trigger.entity) {
        v_input.fire_held = false;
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
    recoil: Res<CameraRecoil>,
    hit_state: Res<HitIndicatorState>,
    net: Res<NetSession>,
    mut text_q: Query<
        (&mut Text, &mut TextColor, Option<&StatusHudText>, Option<&WeaponHudText>, Option<&HealthHudText>, Option<&CombatBannerText>),
    >,
    mut hp_fill_q: Query<(&mut Node, &mut BackgroundColor), (With<HealthBarFill>, Without<DamageVignette>, Without<HitmarkerBox>, Without<CrosshairTick>, Without<CombatBannerBox>)>,
    mut vignette_q: Query<&mut Node, (With<DamageVignette>, Without<HealthBarFill>, Without<HitmarkerBox>, Without<CrosshairTick>, Without<CombatBannerBox>)>,
    mut hitmarker_q: Query<(&mut Node, &mut BorderColor), (With<HitmarkerBox>, Without<DamageVignette>, Without<HealthBarFill>, Without<CrosshairTick>, Without<CombatBannerBox>)>,
    mut tick_q: Query<(&CrosshairTick, &mut Node), (Without<HitmarkerBox>, Without<DamageVignette>, Without<HealthBarFill>, Without<CombatBannerBox>)>,
    mut banner_parent_q: Query<&mut Node, (With<CombatBannerBox>, Without<CrosshairTick>, Without<HitmarkerBox>, Without<DamageVignette>, Without<HealthBarFill>)>,
) {
    let Ok((player, tf)) = player_q.single() else {
        return;
    };

    let active_slot = player.loadout.active();
    let spec = active_slot.spec();
    let spread_px = (if player.aiming {
        8.0
    } else {
        14.0
    }) + recoil.pitch_offset * 120.0
        + if !player.grounded { 8.0 } else { 0.0 };

    for (tick, mut node) in &mut tick_q {
        let half_w = if tick.dir.x.abs() > 0.5 { 5.0 } else { 1.0 };
        let half_h = if tick.dir.y.abs() > 0.5 { 5.0 } else { 1.0 };
        node.margin.left = Val::Px(-half_w + tick.dir.x * spread_px);
        node.margin.top = Val::Px(-half_h + tick.dir.y * spread_px);
    }

    if let Ok((mut node, mut border)) = hitmarker_q.single_mut() {
        if hit_state.hitmarker_timer > 0.0 {
            node.display = Display::Flex;
            let color = if hit_state.hitmarker_headshot {
                Color::srgb(1.0, 0.25, 0.12)
            } else {
                Color::WHITE
            };
            *border = BorderColor::all(color);
        } else {
            node.display = Display::None;
        }
    }

    if let Ok(mut node) = vignette_q.single_mut() {
        node.display = if hit_state.damage_vignette_timer > 0.0 || !player.health.alive {
            Display::Flex
        } else {
            Display::None
        };
    }

    if let Ok((mut fill_node, mut fill_bg)) = hp_fill_q.single_mut() {
        let pct = (player.health.hp as f32 / player.health.max_hp as f32).clamp(0.0, 1.0) * 100.0;
        fill_node.width = Val::Percent(pct);
        fill_bg.0 = if player.health.hp > 60 {
            Color::srgb(0.0, 1.0, 0.62)
        } else if player.health.hp > 30 {
            Color::srgb(1.0, 0.68, 0.0)
        } else {
            Color::srgb(1.0, 0.22, 0.22)
        };
    }

    let lock_hint = if !player.health.alive {
        format!("ELIMINATED — Respawning in {:.1}s", player.health.respawn_timer.max(0.0))
    } else if lock_state.locked {
        "LMB Shoot • RMB Aim • R Reload • 1-4 Weapons • Esc Pause".to_string()
    } else {
        "Click Arena to Lock Aim • WASD Move • R Reload".to_string()
    };

    let ammo_line = if active_slot.is_reloading() {
        format!("RELOADING... {:.1}s", active_slot.reloading_remaining)
    } else {
        format!("AMMO {} / {}", active_slot.mag_ammo, active_slot.reserve_ammo)
    };

    for (mut text, mut color, is_status, is_weapon, is_health, is_banner) in &mut text_q {
        if is_status.is_some() {
            let net_line = if net.is_multiplayer() {
                let phase = match net.room_status {
                    Some(MatchState::Waiting) => format!("WAITING ({}/{} PLAYERS)", net.player_count, net.max_players),
                    Some(MatchState::Countdown) => format!("STARTING IN {}s ({}/{})", net.countdown_secs.unwrap_or(0), net.player_count, net.max_players),
                    Some(MatchState::InProgress) => {
                        let t = net.match_timer_secs.unwrap_or(0);
                        format!("LIVE {:02}:{:02} | {}/{} PLAYERS", t / 60, t % 60, net.player_count, net.max_players)
                    }
                    Some(MatchState::Finished | MatchState::Results) => "MATCH FINISHED".to_string(),
                    None => if net.connected { "CONNECTED".to_string() } else { "CONNECTING WS...".to_string() },
                };
                let err_suffix = net.last_error.as_ref().map(|e| format!(" | ERR: {e}")).unwrap_or_default();
                format!("ROOM {} • {}{}\n", net.room_code, phase, err_suffix)
            } else {
                String::new()
            };
            text.0 = format!(
                "{}CAMPUS SECTOR 01 | {:?} | {:?} | ({:.1}, {:.1}, {:.1})\n{}",
                net_line,
                player.motion_state,
                settings.quality,
                tf.translation.x,
                tf.translation.y,
                tf.translation.z,
                lock_hint
            );
        } else if is_weapon.is_some() {
            text.0 = format!("{} • {}\n{}", spec.short_code, spec.name, ammo_line);
            color.0 = if active_slot.is_reloading() {
                Color::srgb(1.0, 0.68, 0.0)
            } else if active_slot.mag_ammo == 0 {
                Color::srgb(1.0, 0.28, 0.25)
            } else {
                Color::srgb(0.0, 1.0, 0.62)
            };
        } else if is_health.is_some() {
            text.0 = format!(
                "HP {}/{} | K {} | D {} | PTS {}",
                player.health.hp,
                player.health.max_hp,
                player.health.eliminations,
                player.health.deaths,
                player.health.score
            );
        } else if is_banner.is_some() {
            text.0 = hit_state.banner_text.clone();
            color.0 = if hit_state.banner_is_kill {
                Color::srgb(1.0, 0.42, 0.0)
            } else {
                Color::srgb(0.0, 1.0, 0.62)
            };
        }
    }

    if let Ok(mut node) = banner_parent_q.single_mut() {
        node.display = if hit_state.banner_timer > 0.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}
