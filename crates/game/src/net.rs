use std::collections::HashMap;

use bevy::prelude::*;
use sba_shared::{
    CharacterMotionState, ClientWsMessage, MatchLeaderboardRow, MatchState, ReplicatedPlayerState,
    SERVER_TICK_RATE_HZ, ServerWsMessage,
};
use uuid::Uuid;

use crate::{
    audio::{SoundEffect, play_sound},
    character::{LimbKind, Player},
    combat::{CombatMaterials, HitIndicatorState, spawn_impact_spark, spawn_tracer},
};

#[derive(Resource)]
pub struct NetSession {
    pub room_id: Option<Uuid>,
    pub self_id: Option<Uuid>,
    pub connected: bool,
    pub room_code: String,
    pub room_status: Option<MatchState>,
    pub countdown_secs: Option<u32>,
    pub match_timer_secs: Option<u32>,
    pub player_count: usize,
    pub max_players: u8,
    pub last_error: Option<String>,
    pub send_accumulator: f32,
    pub heartbeat_accumulator: f32,
    pub input_seq: u32,
    pub pending_jump: bool,
    pub leaderboard: Vec<MatchLeaderboardRow>,
    pub remote_targets: HashMap<Uuid, ReplicatedPlayerState>,
}

impl Default for NetSession {
    fn default() -> Self {
        Self {
            room_id: read_room_id_from_env_or_url(),
            self_id: None,
            connected: false,
            room_code: String::new(),
            room_status: None,
            countdown_secs: None,
            match_timer_secs: None,
            player_count: 0,
            max_players: 20,
            last_error: None,
            send_accumulator: 0.0,
            heartbeat_accumulator: 0.0,
            input_seq: 0,
            pending_jump: false,
            leaderboard: Vec::new(),
            remote_targets: HashMap::new(),
        }
    }
}

impl NetSession {
    pub fn is_multiplayer(&self) -> bool {
        self.room_id.is_some()
    }
}

#[derive(Component)]
pub struct RemotePlayer {
    pub student_id: Uuid,
    pub anim_phase: f32,
}

#[derive(Component)]
pub struct RemotePart {
    pub kind: LimbKind,
}

#[derive(Component)]
pub struct RemoteHealthFill {
    pub student_id: Uuid,
}

#[derive(Resource)]
struct RemotePlayerAssets {
    torso_mesh: Handle<Mesh>,
    head_mesh: Handle<Mesh>,
    arm_mesh: Handle<Mesh>,
    leg_mesh: Handle<Mesh>,
    weapon_mesh: Handle<Mesh>,
    hp_bg_mesh: Handle<Mesh>,
    hp_fill_mesh: Handle<Mesh>,
    armor_mat: Handle<StandardMaterial>,
    visor_mat: Handle<StandardMaterial>,
    limb_mat: Handle<StandardMaterial>,
    weapon_mat: Handle<StandardMaterial>,
    hp_bg_mat: Handle<StandardMaterial>,
    hp_fill_mat: Handle<StandardMaterial>,
}

pub struct MultiplayerPlugin;

impl Plugin for MultiplayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NetSession>()
            .add_systems(Startup, (init_remote_assets, connect_if_multiplayer))
            .add_systems(
                Update,
                (
                    poll_network_events,
                    sync_remote_players,
                    animate_remote_players,
                ),
            );
    }
}

fn read_room_id_from_env_or_url() -> Option<Uuid> {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(search) = window.location().search() {
                if let Some(raw) = search
                    .trim_start_matches('?')
                    .split('&')
                    .find_map(|part| part.strip_prefix("room="))
                {
                    if let Ok(uuid) = Uuid::parse_str(raw.trim()) {
                        return Some(uuid);
                    }
                }
            }
        }
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("SBA_ROOM_ID")
            .ok()
            .and_then(|s| Uuid::parse_str(s.trim()).ok())
    }
}

fn init_remote_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(RemotePlayerAssets {
        torso_mesh: meshes.add(Cuboid::new(0.52, 0.66, 0.28)),
        head_mesh: meshes.add(Cuboid::new(0.32, 0.32, 0.32)),
        arm_mesh: meshes.add(Cuboid::new(0.16, 0.56, 0.16)),
        leg_mesh: meshes.add(Cuboid::new(0.20, 0.72, 0.22)),
        weapon_mesh: meshes.add(Cuboid::new(0.09, 0.12, 0.72)),
        hp_bg_mesh: meshes.add(Cuboid::new(0.92, 0.10, 0.05)),
        hp_fill_mesh: meshes.add(Cuboid::new(0.88, 0.07, 0.07)),
        armor_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.22, 0.30),
            metallic: 0.4,
            perceptual_roughness: 0.45,
            ..default()
        }),
        visor_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.0, 1.0, 0.62),
            emissive: LinearRgba::new(0.0, 1.2, 0.75, 1.0),
            ..default()
        }),
        limb_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.19, 0.26, 0.34),
            perceptual_roughness: 0.6,
            ..default()
        }),
        weapon_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.13),
            metallic: 0.75,
            ..default()
        }),
        hp_bg_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.05, 0.05, 0.08, 0.9),
            unlit: true,
            ..default()
        }),
        hp_fill_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.0, 1.0, 0.62),
            emissive: LinearRgba::new(0.0, 1.1, 0.65, 1.0),
            unlit: true,
            ..default()
        }),
    });
}

fn connect_if_multiplayer(mut net: ResMut<NetSession>) {
    let Some(room_id) = net.room_id else {
        return;
    };
    #[cfg(target_arch = "wasm32")]
    {
        if let Err(err) = wasm_ws::connect(room_id) {
            net.last_error = Some(err);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = room_id;
        net.last_error = Some("Native WebSocket client runs in browser WASM builds.".to_string());
    }
}

pub fn send_ws_message(msg: &ClientWsMessage) {
    #[cfg(target_arch = "wasm32")]
    wasm_ws::send(msg);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = msg;
}

pub fn send_input_if_due(
    dt: f32,
    net: &mut NetSession,
    move_x: f32,
    move_y: f32,
    yaw: f32,
    pitch: f32,
    sprint: bool,
    aim: bool,
    jump: bool,
    weapon_slot: u8,
) {
    if !net.is_multiplayer() {
        return;
    }
    if jump {
        net.pending_jump = true;
    }
    net.send_accumulator += dt;
    let interval = 1.0 / (SERVER_TICK_RATE_HZ as f32);
    if net.send_accumulator >= interval {
        net.send_accumulator -= interval;
        net.input_seq = net.input_seq.wrapping_add(1);
        let msg = ClientWsMessage::PlayerInput {
            seq: net.input_seq,
            move_x,
            move_y,
            yaw,
            pitch,
            sprint,
            aim,
            jump: net.pending_jump,
            weapon_slot,
        };
        net.pending_jump = false;
        send_ws_message(&msg);
    }

    net.heartbeat_accumulator += dt;
    if net.heartbeat_accumulator >= 5.0 {
        net.heartbeat_accumulator = 0.0;
        send_ws_message(&ClientWsMessage::PlayerHeartbeat { client_time_ms: 0 });
    }
}

fn poll_network_events(
    mut commands: Commands,
    fx_mats: Res<CombatMaterials>,
    mut net: ResMut<NetSession>,
    mut hit_state: ResMut<HitIndicatorState>,
    mut player_q: Query<(&mut Player, &mut Transform)>,
) {
    if !net.is_multiplayer() {
        return;
    }

    #[cfg(target_arch = "wasm32")]
    let (connected, err_opt, events) = wasm_ws::drain_events();
    #[cfg(not(target_arch = "wasm32"))]
    let (connected, err_opt, events): (bool, Option<String>, Vec<ServerWsMessage>) =
        (false, net.last_error.clone(), Vec::new());

    net.connected = connected;
    if let Some(err) = err_opt {
        net.last_error = Some(err);
    }

    for msg in events {
        match msg {
            ServerWsMessage::RoomJoined {
                room,
                self_id,
                players,
            } => {
                net.self_id = Some(self_id);
                net.room_code = room.room_code;
                net.room_status = Some(room.status);
                net.countdown_secs = room.countdown_remaining;
                net.match_timer_secs = room.time_remaining_secs;
                net.max_players = room.max_players;
                net.player_count = players.len();
                send_ws_message(&ClientWsMessage::RoomReady { ready: true });
                hit_state.banner_text = format!("JOINED ROOM {} ({}/{})", net.room_code, net.player_count, net.max_players);
                hit_state.banner_timer = 2.0;
                hit_state.banner_is_kill = false;
            }
            ServerWsMessage::PlayerJoined { player } => {
                net.player_count += 1;
                hit_state.banner_text = format!("{} JOINED THE ARENA", player.full_name.to_uppercase());
                hit_state.banner_timer = 1.6;
                hit_state.banner_is_kill = false;
            }
            ServerWsMessage::PlayerLeft { student_id, .. } => {
                net.remote_targets.remove(&student_id);
                net.player_count = net.player_count.saturating_sub(1);
            }
            ServerWsMessage::GameCountdown { seconds_remaining } => {
                net.room_status = Some(MatchState::Countdown);
                net.countdown_secs = Some(seconds_remaining);
            }
            ServerWsMessage::GameStarted { duration_secs } => {
                net.room_status = Some(MatchState::InProgress);
                net.countdown_secs = None;
                net.match_timer_secs = Some(duration_secs);
                hit_state.banner_text = "MATCH STARTED — ELIMINATE RIVALS!".to_string();
                hit_state.banner_timer = 2.4;
                hit_state.banner_is_kill = true;
            }
            ServerWsMessage::GameTimer { seconds_remaining } => {
                net.room_status = Some(MatchState::InProgress);
                net.match_timer_secs = Some(seconds_remaining);
            }
            ServerWsMessage::PlayerStateSnapshot { players, .. } => {
                net.player_count = players.len();
                let mut seen = Vec::with_capacity(players.len());
                for st in players {
                    if Some(st.student_id) == net.self_id {
                        if let Ok((mut local, mut tf)) = player_q.single_mut() {
                            local.health.hp = st.hp;
                            local.health.alive = st.alive;
                            local.health.eliminations = st.kills;
                            local.health.deaths = st.deaths;
                            local.health.score = st.score;

                            // Reconcile local position gently or snap on respawn/teleport
                            let server_pos = Vec3::from_array(st.pos);
                            let drift = tf.translation.distance(server_pos);
                            if drift > 3.2 {
                                tf.translation = server_pos;
                            } else if drift > 0.45 {
                                tf.translation = tf.translation.lerp(server_pos, 0.25);
                            }

                            // Authoritative magazine ammo sync on active weapon
                            let active = local.loadout.active_mut();
                            if active.weapon_id == st.weapon_id {
                                active.mag_ammo = st.mag_ammo;
                                active.reserve_ammo = st.reserve_ammo;
                            }
                        }
                    } else {
                        seen.push(st.student_id);
                        net.remote_targets.insert(st.student_id, st);
                    }
                }
                net.remote_targets.retain(|id, _| seen.contains(id));
            }
            ServerWsMessage::PlayerShot {
                shooter_id,
                weapon_id,
                start,
                end,
                hit_target,
            } => {
                if Some(shooter_id) != net.self_id {
                    spawn_tracer(
                        &mut commands,
                        &fx_mats,
                        Vec3::from_array(start),
                        Vec3::from_array(end),
                        false,
                    );
                    spawn_impact_spark(&mut commands, &fx_mats, Vec3::from_array(end), hit_target);
                    play_sound(SoundEffect::Shoot(weapon_id));
                }
            }
            ServerWsMessage::PlayerDamaged {
                target_id,
                attacker_id,
                headshot,
                ..
            } => {
                if Some(target_id) == net.self_id {
                    hit_state.damage_vignette_timer = 0.35;
                    play_sound(SoundEffect::PlayerDamaged);
                } else if Some(attacker_id) == net.self_id {
                    hit_state.hitmarker_timer = 0.20;
                    hit_state.hitmarker_headshot = headshot;
                    if headshot {
                        play_sound(SoundEffect::Headshot);
                        hit_state.banner_text = "HEADSHOT!".to_string();
                        hit_state.banner_timer = 0.9;
                        hit_state.banner_is_kill = false;
                    } else {
                        play_sound(SoundEffect::HitMarker);
                    }
                }
            }
            ServerWsMessage::PlayerEliminated {
                victim_id,
                victim_name,
                attacker_id,
                attacker_name,
                headshot,
                points_awarded,
                ..
            } => {
                if Some(attacker_id) == net.self_id {
                    play_sound(SoundEffect::Elimination);
                    hit_state.banner_text = format!(
                        "ELIMINATED {} +{} PTS{}",
                        victim_name,
                        points_awarded,
                        if headshot { " (HEADSHOT)" } else { "" }
                    );
                    hit_state.banner_timer = 2.4;
                    hit_state.banner_is_kill = true;
                } else if Some(victim_id) == net.self_id {
                    hit_state.banner_text =
                        format!("ELIMINATED BY {} — RESPAWNING", attacker_name);
                    hit_state.banner_timer = 3.0;
                    hit_state.banner_is_kill = false;
                }
            }
            ServerWsMessage::ScoreUpdated {
                student_id,
                kills,
                deaths,
                score,
                ..
            } => {
                if Some(student_id) == net.self_id {
                    if let Ok((mut local, _)) = player_q.single_mut() {
                        local.health.eliminations = kills;
                        local.health.deaths = deaths;
                        local.health.score = score;
                    }
                }
            }
            ServerWsMessage::LeaderboardUpdated { entries }
            | ServerWsMessage::GameResults { entries } => {
                net.leaderboard = entries;
            }
            ServerWsMessage::GameFinished { winner_name, .. } => {
                net.room_status = Some(MatchState::Finished);
                net.match_timer_secs = Some(0);
                hit_state.banner_text = match winner_name {
                    Some(w) => format!("MATCH COMPLETE — WINNER: {}", w.to_uppercase()),
                    None => "MATCH COMPLETE".to_string(),
                };
                hit_state.banner_timer = 5.0;
                hit_state.banner_is_kill = true;
            }
            ServerWsMessage::Error { message, .. } => {
                net.last_error = Some(message);
            }
        }
    }
}

fn sync_remote_players(
    time: Res<Time>,
    net: Res<NetSession>,
    assets: Res<RemotePlayerAssets>,
    mut commands: Commands,
    mut remote_q: Query<(Entity, &mut RemotePlayer, &mut Transform, &mut Visibility)>,
    mut hp_q: Query<(&RemoteHealthFill, &mut Transform), Without<RemotePlayer>>,
) {
    if !net.is_multiplayer() {
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let mut existing_ids = Vec::new();

    for (entity, remote, mut tf, mut vis) in &mut remote_q {
        if let Some(target) = net.remote_targets.get(&remote.student_id) {
            existing_ids.push(remote.student_id);
            let target_pos = Vec3::from_array(target.pos);
            if tf.translation.distance(target_pos) > 4.0 {
                tf.translation = target_pos;
            } else {
                tf.translation = tf.translation.lerp(target_pos, (14.0 * dt).min(1.0));
            }
            let target_rot = if target.alive {
                Quat::from_rotation_y(target.yaw)
            } else {
                Quat::from_rotation_x(1.42)
            };
            tf.rotation = tf.rotation.slerp(target_rot, (14.0 * dt).min(1.0));
            *vis = if target.alive {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        } else {
            commands.entity(entity).despawn();
        }
    }

    for (sid, target) in &net.remote_targets {
        if existing_ids.contains(sid) {
            continue;
        }
        let entity = commands
            .spawn((
                RemotePlayer {
                    student_id: *sid,
                    anim_phase: 0.0,
                },
                Transform::from_translation(Vec3::from_array(target.pos))
                    .with_rotation(Quat::from_rotation_y(target.yaw)),
                Visibility::Inherited,
            ))
            .id();

        commands.entity(entity).with_children(|parent| {
            parent.spawn((
                Mesh3d(assets.torso_mesh.clone()),
                MeshMaterial3d(assets.armor_mat.clone()),
                Transform::from_xyz(0.0, 1.05, 0.0),
                RemotePart { kind: LimbKind::Torso },
            ));
            parent
                .spawn((
                    Mesh3d(assets.head_mesh.clone()),
                    MeshMaterial3d(assets.armor_mat.clone()),
                    Transform::from_xyz(0.0, 1.60, 0.0),
                    RemotePart { kind: LimbKind::Head },
                ))
                .with_children(|head| {
                    head.spawn((
                        Mesh3d(assets.hp_bg_mesh.clone()),
                        MeshMaterial3d(assets.visor_mat.clone()),
                        Transform::from_xyz(0.0, 0.02, -0.16).with_scale(Vec3::new(0.3, 1.0, 1.0)),
                    ));
                });
            parent.spawn((
                Mesh3d(assets.arm_mesh.clone()),
                MeshMaterial3d(assets.limb_mat.clone()),
                Transform::from_xyz(-0.36, 1.06, 0.0),
                RemotePart { kind: LimbKind::LeftArm },
            ));
            parent
                .spawn((
                    Mesh3d(assets.arm_mesh.clone()),
                    MeshMaterial3d(assets.limb_mat.clone()),
                    Transform::from_xyz(0.36, 1.06, 0.0),
                    RemotePart { kind: LimbKind::RightArm },
                ))
                .with_children(|arm| {
                    arm.spawn((
                        Mesh3d(assets.weapon_mesh.clone()),
                        MeshMaterial3d(assets.weapon_mat.clone()),
                        Transform::from_xyz(0.0, -0.22, -0.34),
                    ));
                });
            parent.spawn((
                Mesh3d(assets.leg_mesh.clone()),
                MeshMaterial3d(assets.limb_mat.clone()),
                Transform::from_xyz(-0.15, 0.36, 0.0),
                RemotePart { kind: LimbKind::LeftLeg },
            ));
            parent.spawn((
                Mesh3d(assets.leg_mesh.clone()),
                MeshMaterial3d(assets.limb_mat.clone()),
                Transform::from_xyz(0.15, 0.36, 0.0),
                RemotePart { kind: LimbKind::RightLeg },
            ));
            parent.spawn((
                Mesh3d(assets.hp_bg_mesh.clone()),
                MeshMaterial3d(assets.hp_bg_mat.clone()),
                Transform::from_xyz(0.0, 2.08, 0.0),
            ));
            parent.spawn((
                Mesh3d(assets.hp_fill_mesh.clone()),
                MeshMaterial3d(assets.hp_fill_mat.clone()),
                Transform::from_xyz(0.0, 2.08, 0.0),
                RemoteHealthFill { student_id: *sid },
            ));
        });
    }

    for (fill, mut fill_tf) in &mut hp_q {
        if let Some(target) = net.remote_targets.get(&fill.student_id) {
            let ratio = (target.hp as f32 / 100.0).clamp(0.0, 1.0);
            fill_tf.scale.x = ratio.max(0.001);
            fill_tf.translation.x = -(1.0 - ratio) * 0.44;
        }
    }
}

fn animate_remote_players(
    time: Res<Time>,
    net: Res<NetSession>,
    mut remote_q: Query<(&mut RemotePlayer, &Children)>,
    mut parts_q: Query<(&RemotePart, &mut Transform), Without<RemotePlayer>>,
) {
    let dt = time.delta_secs();
    for (mut remote, children) in &mut remote_q {
        let Some(target) = net.remote_targets.get(&remote.student_id) else {
            continue;
        };
        let (freq, amp) = match target.motion_state {
            CharacterMotionState::Idle => (2.0, 0.04),
            CharacterMotionState::Walk => (7.5, 0.35),
            CharacterMotionState::Run => (10.5, 0.55),
            CharacterMotionState::Sprint => (14.0, 0.78),
            CharacterMotionState::Jump | CharacterMotionState::Fall => (3.0, 0.25),
        };
        remote.anim_phase += dt * freq;
        let swing = remote.anim_phase.sin() * amp;

        for child in children.iter() {
            let Ok((part, mut tf)) = parts_q.get_mut(child) else {
                continue;
            };
            match part.kind {
                LimbKind::LeftLeg => tf.rotation = Quat::from_rotation_x(swing),
                LimbKind::RightLeg => tf.rotation = Quat::from_rotation_x(-swing),
                LimbKind::LeftArm => {
                    tf.rotation =
                        Quat::from_rotation_x(if target.reloading { 0.45 } else { -swing * 0.7 });
                }
                LimbKind::RightArm => {
                    let pitch = if target.reloading {
                        0.22
                    } else if target.aiming {
                        1.32
                    } else {
                        0.65 + swing * 0.35
                    };
                    tf.rotation = Quat::from_rotation_x(pitch);
                }
                LimbKind::Torso => {
                    tf.translation.y = 1.05 + (remote.anim_phase * 2.0).sin().abs() * amp * 0.06;
                }
                LimbKind::Head => {
                    tf.translation.y = 1.60 + (remote.anim_phase * 2.0).sin().abs() * amp * 0.06;
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_ws {
    use std::{cell::RefCell, collections::VecDeque};

    use sba_shared::{ClientWsMessage, ServerWsMessage};
    use uuid::Uuid;
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{CloseEvent, ErrorEvent, MessageEvent, WebSocket};

    struct WsHolder {
        socket: WebSocket,
        connected: bool,
        last_error: Option<String>,
        inbox: VecDeque<ServerWsMessage>,
        _on_open: Closure<dyn FnMut()>,
        _on_msg: Closure<dyn FnMut(MessageEvent)>,
        _on_err: Closure<dyn FnMut(ErrorEvent)>,
        _on_close: Closure<dyn FnMut(CloseEvent)>,
    }

    thread_local! {
        static WS_STATE: RefCell<Option<WsHolder>> = const { RefCell::new(None) };
    }

    pub fn connect(room_id: Uuid) -> Result<(), String> {
        let window = web_sys::window().ok_or("No browser window")?;
        let loc = window.location();
        let proto = loc.protocol().unwrap_or_else(|_| "http:".into());
        let host = loc.host().unwrap_or_else(|_| "127.0.0.1:8085".into());
        let ws_proto = if proto == "https:" { "wss:" } else { "ws:" };
        let url = format!("{ws_proto}//{host}/ws/game/{room_id}");

        let socket = WebSocket::new(&url).map_err(|e| format!("WebSocket init error: {e:?}"))?;

        let on_open = Closure::wrap(Box::new(move || {
            WS_STATE.with(|cell| {
                if let Some(holder) = cell.borrow_mut().as_mut() {
                    holder.connected = true;
                    holder.last_error = None;
                }
            });
        }) as Box<dyn FnMut()>);

        let on_msg = Closure::wrap(Box::new(move |ev: MessageEvent| {
            if let Some(txt) = ev.data().as_string() {
                if let Ok(parsed) = serde_json::from_str::<ServerWsMessage>(&txt) {
                    WS_STATE.with(|cell| {
                        if let Some(holder) = cell.borrow_mut().as_mut() {
                            holder.inbox.push_back(parsed);
                        }
                    });
                }
            }
        }) as Box<dyn FnMut(MessageEvent)>);

        let on_err = Closure::wrap(Box::new(move |_ev: ErrorEvent| {
            WS_STATE.with(|cell| {
                if let Some(holder) = cell.borrow_mut().as_mut() {
                    holder.last_error = Some("WebSocket connection error (ensure you are signed in).".to_string());
                }
            });
        }) as Box<dyn FnMut(ErrorEvent)>);

        let on_close = Closure::wrap(Box::new(move |_ev: CloseEvent| {
            WS_STATE.with(|cell| {
                if let Some(holder) = cell.borrow_mut().as_mut() {
                    holder.connected = false;
                }
            });
        }) as Box<dyn FnMut(CloseEvent)>);

        socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        socket.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        socket.set_onerror(Some(on_err.as_ref().unchecked_ref()));
        socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));

        WS_STATE.with(|cell| {
            *cell.borrow_mut() = Some(WsHolder {
                socket,
                connected: false,
                last_error: None,
                inbox: VecDeque::new(),
                _on_open: on_open,
                _on_msg: on_msg,
                _on_err: on_err,
                _on_close: on_close,
            });
        });

        Ok(())
    }

    pub fn send(msg: &ClientWsMessage) {
        let Ok(json) = serde_json::to_string(msg) else {
            return;
        };
        WS_STATE.with(|cell| {
            if let Some(holder) = cell.borrow().as_ref() {
                if holder.connected {
                    let _ = holder.socket.send_with_str(&json);
                }
            }
        });
    }

    pub fn drain_events() -> (bool, Option<String>, Vec<ServerWsMessage>) {
        WS_STATE.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(holder) = borrow.as_mut() else {
                return (false, None, Vec::new());
            };
            let events = holder.inbox.drain(..).collect();
            (holder.connected, holder.last_error.clone(), events)
        })
    }
}
