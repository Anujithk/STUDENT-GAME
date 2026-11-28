use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use chrono::{DateTime, Utc};
use rand::Rng;
use sba_shared::{
    ArenaBoxCollider, CharacterMotionState, ClientWsMessage, CreateRoomRequest,
    DEFAULT_COUNTDOWN_SECS, FireRejectReason, GameMode, HealthState, HitZone, MAX_ROOM_PLAYERS,
    MatchLeaderboardRow, MatchState, MovementStepInput, MovementStepState, ReplicatedPlayerState,
    RoomDetailResponse, RoomSummary, SERVER_TICK_RATE_HZ, ServerWsMessage, TICK_DT_SECS,
    WaitingPlayerInfo, WeaponLoadout, campus_arena_boxes, deterministic_spread_pair,
    player_spawn_points, raycast_arena, raycast_combatant_hitbox, step_player_movement,
};
use sqlx::{FromRow, PgPool};
use tokio::sync::{RwLock, mpsc};
use uuid::Uuid;

use crate::{auth::StudentRow, error::AppError};

const ROOM_CODE_CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

pub struct PlayerRuntime {
    pub student_id: Uuid,
    pub full_name: String,
    pub branch_code: String,
    pub semester: String,
    pub ready: bool,
    pub connected: bool,
    pub spawn_index: usize,
    pub movement: MovementStepState,
    pub yaw: f32,
    pub pitch: f32,
    pub aiming: bool,
    pub pending_input: Option<MovementStepInput>,
    pub last_input_seq: u32,
    pub loadout: WeaponLoadout,
    pub health: HealthState,
    pub assists: u32,
    pub damage_contributors: HashMap<Uuid, Instant>,
    pub outbound_tx: Option<mpsc::Sender<ServerWsMessage>>,
    pub packet_window_start: Instant,
    pub packets_in_window: u32,
    pub invalid_fire_count: u32,
    pub shot_counter: u64,
}

impl PlayerRuntime {
    fn new(student: &StudentRow, spawn_index: usize) -> Self {
        let spawns = player_spawn_points();
        let sp = spawns[spawn_index % spawns.len()];
        let base_y = if spawn_index % spawns.len() == 5 { 2.0 } else { 0.0 };
        Self {
            student_id: student.id,
            full_name: student.full_name.clone(),
            branch_code: student.branch_code.clone(),
            semester: student.semester_code.clone(),
            ready: false,
            connected: false,
            spawn_index,
            movement: MovementStepState {
                pos: [sp[0], base_y, sp[2]],
                vel: [0.0, 0.0, 0.0],
                grounded: true,
                motion_state: CharacterMotionState::Idle,
            },
            yaw: 0.0,
            pitch: -0.1,
            aiming: false,
            pending_input: None,
            last_input_seq: 0,
            loadout: WeaponLoadout::default(),
            health: HealthState::default(),
            assists: 0,
            damage_contributors: HashMap::new(),
            outbound_tx: None,
            packet_window_start: Instant::now(),
            packets_in_window: 0,
            invalid_fire_count: 0,
            shot_counter: 0,
        }
    }

    fn reset_for_match(&mut self, spawn_index: usize) {
        let spawns = player_spawn_points();
        let sp = spawns[spawn_index % spawns.len()];
        let base_y = if spawn_index % spawns.len() == 5 { 2.0 } else { 0.0 };
        self.spawn_index = spawn_index;
        self.movement = MovementStepState {
            pos: [sp[0], base_y, sp[2]],
            vel: [0.0, 0.0, 0.0],
            grounded: true,
            motion_state: CharacterMotionState::Idle,
        };
        self.health = HealthState::default();
        self.loadout = WeaponLoadout::default();
        self.assists = 0;
        self.damage_contributors.clear();
        self.pending_input = None;
    }

    fn to_waiting_info(&self) -> WaitingPlayerInfo {
        WaitingPlayerInfo {
            student_id: self.student_id,
            full_name: self.full_name.clone(),
            branch_code: self.branch_code.clone(),
            semester: self.semester.clone(),
            ready: self.ready,
            connected: self.connected,
            kills: self.health.eliminations,
            deaths: self.health.deaths,
            score: self.health.score,
        }
    }

    fn to_replicated_state(&self) -> ReplicatedPlayerState {
        let active = self.loadout.active();
        ReplicatedPlayerState {
            student_id: self.student_id,
            full_name: self.full_name.clone(),
            branch_code: self.branch_code.clone(),
            pos: self.movement.pos,
            vel: self.movement.vel,
            yaw: self.yaw,
            pitch: self.pitch,
            motion_state: self.movement.motion_state,
            aiming: self.aiming,
            reloading: active.is_reloading(),
            weapon_id: active.weapon_id,
            mag_ammo: active.mag_ammo,
            reserve_ammo: active.reserve_ammo,
            hp: self.health.hp,
            alive: self.health.alive,
            last_input_seq: self.last_input_seq,
            kills: self.health.eliminations,
            deaths: self.health.deaths,
            score: self.health.score,
        }
    }
}

pub struct GameRoomRuntime {
    pub id: Uuid,
    pub room_code: String,
    pub name: String,
    pub game_mode: GameMode,
    pub max_players: u8,
    pub min_players: u8,
    pub match_duration_secs: u32,
    pub status: MatchState,
    pub host_student_id: Option<Uuid>,
    pub host_name: String,
    pub created_at: DateTime<Utc>,
    pub countdown_remaining_secs: f32,
    pub match_remaining_secs: f32,
    pub last_broadcast_countdown: Option<u32>,
    pub last_broadcast_timer: Option<u32>,
    pub server_tick: u64,
    pub players: HashMap<Uuid, PlayerRuntime>,
    pub next_spawn_cursor: usize,
}

impl GameRoomRuntime {
    pub fn summary(&self) -> RoomSummary {
        RoomSummary {
            id: self.id,
            room_code: self.room_code.clone(),
            name: self.name.clone(),
            game_mode: self.game_mode,
            max_players: self.max_players,
            min_players: self.min_players,
            joined_players: self.players.len(),
            match_duration_secs: self.match_duration_secs,
            status: self.status,
            countdown_remaining: if self.status == MatchState::Countdown {
                Some(self.countdown_remaining_secs.ceil().max(0.0) as u32)
            } else {
                None
            },
            time_remaining_secs: if self.status == MatchState::InProgress {
                Some(self.match_remaining_secs.ceil().max(0.0) as u32)
            } else {
                None
            },
            host_student_id: self.host_student_id,
            host_name: self.host_name.clone(),
            created_at: self.created_at,
        }
    }

    pub fn detail(&self) -> RoomDetailResponse {
        let mut players: Vec<WaitingPlayerInfo> =
            self.players.values().map(PlayerRuntime::to_waiting_info).collect();
        players.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.kills.cmp(&a.kills))
                .then_with(|| a.full_name.cmp(&b.full_name))
        });
        RoomDetailResponse {
            room: self.summary(),
            players,
        }
    }

    pub fn leaderboard_rows(&self) -> Vec<MatchLeaderboardRow> {
        let mut list: Vec<&PlayerRuntime> = self.players.values().collect();
        list.sort_by(|a, b| {
            b.health
                .score
                .cmp(&a.health.score)
                .then_with(|| b.health.eliminations.cmp(&a.health.eliminations))
                .then_with(|| a.health.deaths.cmp(&b.health.deaths))
                .then_with(|| a.full_name.cmp(&b.full_name))
        });

        list.into_iter()
            .enumerate()
            .map(|(i, p)| MatchLeaderboardRow {
                rank: i + 1,
                student_id: p.student_id,
                full_name: p.full_name.clone(),
                branch_code: p.branch_code.clone(),
                semester: p.semester.clone(),
                kills: p.health.eliminations,
                deaths: p.health.deaths,
                assists: p.assists,
                score: p.health.score,
            })
            .collect()
    }

    pub fn broadcast(&self, msg: &ServerWsMessage) {
        for p in self.players.values() {
            if let Some(tx) = &p.outbound_tx {
                let _ = tx.try_send(msg.clone());
            }
        }
    }

    pub fn start_countdown(&mut self, seconds: u32) {
        if self.status != MatchState::Waiting {
            return;
        }
        self.status = MatchState::Countdown;
        self.countdown_remaining_secs = seconds as f32;
        self.last_broadcast_countdown = Some(seconds);
        self.broadcast(&ServerWsMessage::GameCountdown {
            seconds_remaining: seconds,
        });
    }

    pub fn begin_match(&mut self) {
        self.status = MatchState::InProgress;
        self.match_remaining_secs = self.match_duration_secs as f32;
        self.last_broadcast_timer = Some(self.match_duration_secs);
        let mut ids: Vec<Uuid> = self.players.keys().copied().collect();
        ids.sort();
        for (idx, id) in ids.into_iter().enumerate() {
            if let Some(p) = self.players.get_mut(&id) {
                p.reset_for_match(idx);
            }
        }
        self.broadcast(&ServerWsMessage::GameStarted {
            duration_secs: self.match_duration_secs,
        });
        let entries = self.leaderboard_rows();
        self.broadcast(&ServerWsMessage::LeaderboardUpdated { entries });
    }
}

pub struct RoomManager {
    pool: PgPool,
    rooms: RwLock<HashMap<Uuid, Arc<RwLock<GameRoomRuntime>>>>,
    arena_boxes: Arc<Vec<ArenaBoxCollider>>,
}

#[derive(FromRow)]
struct RoomDbRow {
    id: Uuid,
    room_code: String,
    name: String,
    game_mode: String,
    max_players: i32,
    min_players: i32,
    match_duration_secs: i32,
    host_student_id: Option<Uuid>,
    host_name: Option<String>,
    created_at: DateTime<Utc>,
}

impl RoomManager {
    pub fn new(pool: PgPool) -> Arc<Self> {
        Arc::new(Self {
            pool,
            rooms: RwLock::new(HashMap::new()),
            arena_boxes: Arc::new(campus_arena_boxes()),
        })
    }

    pub async fn load_existing_rooms(self: &Arc<Self>) -> Result<(), sqlx::Error> {
        let rows = sqlx::query_as::<_, RoomDbRow>(
            r#"
            SELECT
                gr.id, gr.room_code, gr.name, gr.game_mode, gr.max_players,
                gr.min_players, gr.match_duration_secs, gr.host_student_id,
                s.full_name AS host_name, gr.created_at
            FROM game_rooms gr
            LEFT JOIN students s ON s.id = gr.host_student_id
            WHERE gr.status IN ('WAITING', 'COUNTDOWN')
            ORDER BY gr.created_at DESC
            LIMIT 50
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let mut map = self.rooms.write().await;
        for row in rows {
            let room_id = row.id;
            let runtime = Arc::new(RwLock::new(GameRoomRuntime {
                id: row.id,
                room_code: row.room_code,
                name: row.name,
                game_mode: GameMode::from_db(&row.game_mode),
                max_players: row.max_players.clamp(2, 20) as u8,
                min_players: row.min_players.clamp(1, 20) as u8,
                match_duration_secs: row.match_duration_secs.max(60) as u32,
                status: MatchState::Waiting,
                host_student_id: row.host_student_id,
                host_name: row.host_name.unwrap_or_else(|| "Arena Host".to_string()),
                created_at: row.created_at,
                countdown_remaining_secs: 0.0,
                match_remaining_secs: 0.0,
                last_broadcast_countdown: None,
                last_broadcast_timer: None,
                server_tick: 0,
                players: HashMap::new(),
                next_spawn_cursor: 0,
            }));
            map.insert(room_id, Arc::clone(&runtime));
            self.spawn_room_loop(room_id, runtime);
        }
        Ok(())
    }

    fn spawn_room_loop(self: &Arc<Self>, room_id: Uuid, room: Arc<RwLock<GameRoomRuntime>>) {
        let mgr = Arc::clone(self);
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_millis(
                (1000 / SERVER_TICK_RATE_HZ) as u64,
            ));
            loop {
                ticker.tick().await;
                let (should_stop, transition_db) = {
                    let mut guard = room.write().await;
                    if matches!(guard.status, MatchState::Finished | MatchState::Results) {
                        (true, None)
                    } else {
                        let db_state = mgr.step_room_tick(&mut guard);
                        (false, db_state)
                    }
                };

                if let Some(new_status) = transition_db {
                    let _ = mgr.persist_room_status(room_id, new_status).await;
                }
                if should_stop {
                    break;
                }
            }
        });
    }

    async fn persist_room_status(&self, room_id: Uuid, status: MatchState) -> Result<(), sqlx::Error> {
        match status {
            MatchState::InProgress => {
                sqlx::query(
                    "UPDATE game_rooms SET status = 'IN_PROGRESS', started_at = NOW() WHERE id = $1",
                )
                .bind(room_id)
                .execute(&self.pool)
                .await?;
            }
            MatchState::Finished => {
                sqlx::query(
                    "UPDATE game_rooms SET status = 'FINISHED', finished_at = NOW() WHERE id = $1",
                )
                .bind(room_id)
                .execute(&self.pool)
                .await?;
            }
            _ => {}
        }
        Ok(())
    }

    fn step_room_tick(&self, room: &mut GameRoomRuntime) -> Option<MatchState> {
        room.server_tick += 1;
        let mut db_transition = None;

        match room.status {
            MatchState::Waiting => {}
            MatchState::Countdown => {
                if room.players.len() < room.min_players as usize {
                    room.status = MatchState::Waiting;
                    room.last_broadcast_countdown = None;
                } else {
                    room.countdown_remaining_secs -= TICK_DT_SECS;
                    let secs_left = room.countdown_remaining_secs.ceil().max(0.0) as u32;
                    if room.last_broadcast_countdown != Some(secs_left) && secs_left > 0 {
                        room.last_broadcast_countdown = Some(secs_left);
                        room.broadcast(&ServerWsMessage::GameCountdown {
                            seconds_remaining: secs_left,
                        });
                    }
                    if room.countdown_remaining_secs <= 0.0 {
                        room.begin_match();
                        db_transition = Some(MatchState::InProgress);
                    }
                }
            }
            MatchState::InProgress => {
                room.match_remaining_secs -= TICK_DT_SECS;
                let secs_left = room.match_remaining_secs.ceil().max(0.0) as u32;
                if room.last_broadcast_timer != Some(secs_left) {
                    room.last_broadcast_timer = Some(secs_left);
                    room.broadcast(&ServerWsMessage::GameTimer {
                        seconds_remaining: secs_left,
                    });
                }
                if room.match_remaining_secs <= 0.0 {
                    room.status = MatchState::Finished;
                    let entries = room.leaderboard_rows();
                    let winner = entries.first().map(|w| (w.student_id, w.full_name.clone()));
                    room.broadcast(&ServerWsMessage::GameFinished {
                        winner_id: winner.as_ref().map(|w| w.0),
                        winner_name: winner.map(|w| w.1),
                    });
                    room.broadcast(&ServerWsMessage::GameResults { entries });
                    db_transition = Some(MatchState::Finished);
                }
            }
            MatchState::Finished | MatchState::Results => {}
        }

        let mut respawn_cursor = room.next_spawn_cursor;
        let mode = room.game_mode;
        for player in room.players.values_mut() {
            player.loadout.tick(TICK_DT_SECS);

            if !player.health.alive {
                if mode == GameMode::FreeForAll {
                    player.health.respawn_timer -= TICK_DT_SECS;
                    if player.health.respawn_timer <= 0.0 {
                        respawn_cursor = (respawn_cursor + 1) % 8;
                        player.health.respawn();
                        let spawns = player_spawn_points();
                        let sp = spawns[respawn_cursor];
                        let base_y = if respawn_cursor == 5 { 2.0 } else { 0.0 };
                        player.movement.pos = [sp[0], base_y, sp[2]];
                        player.movement.vel = [0.0, 0.0, 0.0];
                        for slot in &mut player.loadout.slots {
                            slot.refill_full();
                        }
                    }
                }
                continue;
            }

            let step_input = player.pending_input.take().unwrap_or(MovementStepInput {
                move_x: 0.0,
                move_y: 0.0,
                yaw: player.yaw,
                sprint: false,
                aim: player.aiming,
                jump: false,
            });
            step_player_movement(
                &mut player.movement,
                step_input,
                TICK_DT_SECS,
                &self.arena_boxes,
            );
        }
        room.next_spawn_cursor = respawn_cursor;

        if !room.players.is_empty() {
            let states: Vec<ReplicatedPlayerState> = room
                .players
                .values()
                .map(PlayerRuntime::to_replicated_state)
                .collect();
            room.broadcast(&ServerWsMessage::PlayerStateSnapshot {
                server_tick: room.server_tick,
                players: states,
            });
        }

        db_transition
    }

    pub async fn list_rooms(&self) -> Vec<RoomSummary> {
        let map = self.rooms.read().await;
        let mut out = Vec::with_capacity(map.len());
        for room_arc in map.values() {
            let room = room_arc.read().await;
            if !matches!(room.status, MatchState::Finished | MatchState::Results) {
                out.push(room.summary());
            }
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        out
    }

    pub async fn get_room_detail(&self, room_id: Uuid) -> Result<RoomDetailResponse, AppError> {
        let room_arc = {
            let map = self.rooms.read().await;
            map.get(&room_id)
                .cloned()
                .ok_or_else(|| AppError::not_found("Game room not found."))?
        };
        let room = room_arc.read().await;
        Ok(room.detail())
    }

    pub async fn create_room(
        self: &Arc<Self>,
        host: &StudentRow,
        req: CreateRoomRequest,
    ) -> Result<RoomSummary, AppError> {
        let name = req.name.trim().to_string();
        if name.len() < 3 || name.len() > 60 {
            return Err(AppError::bad_request(
                "Room name must be between 3 and 60 characters.",
            ));
        }
        let max_players = req.max_players.unwrap_or(MAX_ROOM_PLAYERS as u8);
        if !(2..=20).contains(&max_players) {
            return Err(AppError::bad_request(
                "Maximum players per match must be between 2 and 20.",
            ));
        }
        let min_players = req.min_players.unwrap_or(2);
        if min_players < 1 || min_players > max_players {
            return Err(AppError::bad_request(
                "Minimum players must be between 1 and maximum players.",
            ));
        }
        let mins = req.match_duration_mins.unwrap_or(10);
        if !matches!(mins, 3 | 5 | 10 | 15 | 20) {
            return Err(AppError::bad_request(
                "Match duration must be 3, 5, 10, 15, or 20 minutes.",
            ));
        }
        let duration_secs = mins * 60;
        let room_code = generate_room_code();

        let id = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO game_rooms (room_code, name, game_mode, max_players, min_players, match_duration_secs, host_student_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
        )
        .bind(&room_code)
        .bind(&name)
        .bind(req.game_mode.as_str())
        .bind(max_players as i32)
        .bind(min_players as i32)
        .bind(duration_secs as i32)
        .bind(host.id)
        .fetch_one(&self.pool)
        .await?;

        let mut players = HashMap::new();
        players.insert(host.id, PlayerRuntime::new(host, 0));

        let runtime = Arc::new(RwLock::new(GameRoomRuntime {
            id,
            room_code,
            name,
            game_mode: req.game_mode,
            max_players,
            min_players,
            match_duration_secs: duration_secs,
            status: MatchState::Waiting,
            host_student_id: Some(host.id),
            host_name: host.full_name.clone(),
            created_at: Utc::now(),
            countdown_remaining_secs: 0.0,
            match_remaining_secs: 0.0,
            last_broadcast_countdown: None,
            last_broadcast_timer: None,
            server_tick: 0,
            players,
            next_spawn_cursor: 1,
        }));

        let summary = {
            let guard = runtime.read().await;
            guard.summary()
        };

        self.rooms.write().await.insert(id, Arc::clone(&runtime));
        self.spawn_room_loop(id, runtime);

        Ok(summary)
    }

    pub async fn join_room(
        &self,
        student: &StudentRow,
        room_id: Uuid,
    ) -> Result<RoomDetailResponse, AppError> {
        let room_arc = {
            let map = self.rooms.read().await;
            map.get(&room_id)
                .cloned()
                .ok_or_else(|| AppError::not_found("Game room not found."))?
        };

        let mut room = room_arc.write().await;
        if matches!(room.status, MatchState::Finished | MatchState::Results) {
            return Err(AppError::conflict("This match has already finished."));
        }

        if !room.players.contains_key(&student.id) {
            if room.players.len() >= room.max_players as usize {
                return Err(AppError::conflict(format!(
                    "Room is full ({} / {} players).",
                    room.players.len(),
                    room.max_players
                )));
            }
            let spawn_idx = room.next_spawn_cursor;
            room.next_spawn_cursor = (room.next_spawn_cursor + 1) % 8;
            let player = PlayerRuntime::new(student, spawn_idx);
            let info = player.to_waiting_info();
            room.players.insert(student.id, player);
            room.broadcast(&ServerWsMessage::PlayerJoined { player: info });
        }

        Ok(room.detail())
    }

    pub async fn join_room_by_code(
        &self,
        student: &StudentRow,
        room_code: &str,
    ) -> Result<RoomDetailResponse, AppError> {
        let code = room_code.trim().to_ascii_uppercase();
        let target_id = {
            let map = self.rooms.read().await;
            let mut found = None;
            for (id, r) in map.iter() {
                if r.read().await.room_code == code {
                    found = Some(*id);
                    break;
                }
            }
            found
        }
        .ok_or_else(|| AppError::not_found("No active room matches that room code."))?;

        self.join_room(student, target_id).await
    }

    pub async fn leave_room(&self, student_id: Uuid, room_id: Uuid) -> Result<(), AppError> {
        let room_arc = {
            let map = self.rooms.read().await;
            map.get(&room_id)
                .cloned()
                .ok_or_else(|| AppError::not_found("Game room not found."))?
        };
        let mut room = room_arc.write().await;
        if room.players.remove(&student_id).is_some() {
            if room.host_student_id == Some(student_id) {
                let next_host = room
                    .players
                    .values()
                    .next()
                    .map(|p| (p.student_id, p.full_name.clone()));
                if let Some((next_id, next_name)) = next_host {
                    room.host_student_id = Some(next_id);
                    room.host_name = next_name;
                } else {
                    room.host_student_id = None;
                }
            }
            room.broadcast(&ServerWsMessage::PlayerLeft {
                student_id,
                reason: "Player left the room".to_string(),
            });
        }
        Ok(())
    }

    pub async fn start_room(
        &self,
        student_id: Uuid,
        room_id: Uuid,
        immediate: bool,
    ) -> Result<RoomSummary, AppError> {
        let room_arc = {
            let map = self.rooms.read().await;
            map.get(&room_id)
                .cloned()
                .ok_or_else(|| AppError::not_found("Game room not found."))?
        };
        let mut room = room_arc.write().await;
        if room.host_student_id != Some(student_id) {
            return Err(AppError::forbidden(
                "Only the room host can manually start the match.",
            ));
        }
        if room.players.len() < room.min_players as usize {
            return Err(AppError::bad_request(format!(
                "At least {} players are required before starting (currently {}).",
                room.min_players,
                room.players.len()
            )));
        }
        if immediate {
            room.begin_match();
            let _ = self.persist_room_status(room_id, MatchState::InProgress).await;
        } else {
            room.start_countdown(DEFAULT_COUNTDOWN_SECS);
        }
        Ok(room.summary())
    }

    pub async fn attach_ws_client(
        &self,
        room_id: Uuid,
        student: &StudentRow,
        tx: mpsc::Sender<ServerWsMessage>,
    ) -> Result<ServerWsMessage, AppError> {
        let room_arc = {
            let map = self.rooms.read().await;
            map.get(&room_id)
                .cloned()
                .ok_or_else(|| AppError::not_found("Game room not found."))?
        };
        let mut room = room_arc.write().await;
        if matches!(room.status, MatchState::Finished | MatchState::Results) {
            return Err(AppError::conflict("Match already ended."));
        }

        if !room.players.contains_key(&student.id) {
            if room.players.len() >= room.max_players as usize {
                return Err(AppError::conflict("Room is full (maximum 20 players)."));
            }
            let spawn_idx = room.next_spawn_cursor;
            room.next_spawn_cursor = (room.next_spawn_cursor + 1) % 8;
            let mut player = PlayerRuntime::new(student, spawn_idx);
            player.connected = true;
            player.outbound_tx = Some(tx);
            let info = player.to_waiting_info();
            room.players.insert(student.id, player);
            room.broadcast(&ServerWsMessage::PlayerJoined { player: info });
        } else if let Some(existing) = room.players.get_mut(&student.id) {
            existing.connected = true;
            existing.outbound_tx = Some(tx);
        }

        let detail = room.detail();
        Ok(ServerWsMessage::RoomJoined {
            room: detail.room,
            self_id: student.id,
            players: detail.players,
        })
    }

    pub async fn detach_ws_client(&self, room_id: Uuid, student_id: Uuid) {
        let room_arc = {
            let map = self.rooms.read().await;
            map.get(&room_id).cloned()
        };
        if let Some(room_arc) = room_arc {
            let mut room = room_arc.write().await;
            if let Some(p) = room.players.get_mut(&student_id) {
                p.connected = false;
                p.outbound_tx = None;
            }
        }
    }

    pub async fn handle_client_message(
        &self,
        room_id: Uuid,
        student_id: Uuid,
        msg: ClientWsMessage,
    ) {
        let room_arc = {
            let map = self.rooms.read().await;
            map.get(&room_id).cloned()
        };
        let Some(room_arc) = room_arc else {
            return;
        };

        let mut suspicious_note: Option<(&'static str, serde_json::Value)> = None;

        {
            let mut room = room_arc.write().await;

            let rate_limited = if let Some(p) = room.players.get_mut(&student_id) {
                if p.packet_window_start.elapsed() >= Duration::from_secs(1) {
                    p.packet_window_start = Instant::now();
                    p.packets_in_window = 0;
                }
                p.packets_in_window += 1;
                if p.packets_in_window > 90 {
                    suspicious_note = Some((
                        "EXCESSIVE_PACKET_RATE",
                        serde_json::json!({ "packets_per_sec": p.packets_in_window }),
                    ));
                    if let Some(tx) = &p.outbound_tx {
                        let _ = tx.try_send(ServerWsMessage::Error {
                            code: "RATE_LIMIT".to_string(),
                            message: "Input rate exceeded server limit.".to_string(),
                        });
                    }
                    true
                } else {
                    false
                }
            } else {
                return;
            };

            if !rate_limited {
                match msg {
                    ClientWsMessage::PlayerInput {
                        seq,
                        move_x,
                        move_y,
                        yaw,
                        pitch,
                        sprint,
                        aim,
                        jump,
                        weapon_slot,
                    } => {
                        if let Some(p) = room.players.get_mut(&student_id) {
                            if seq >= p.last_input_seq || p.last_input_seq - seq > 10_000 {
                                p.last_input_seq = seq;
                            }
                            if yaw.is_finite() {
                                p.yaw = yaw;
                            }
                            if pitch.is_finite() {
                                p.pitch = pitch.clamp(-1.15, 0.7);
                            }
                            p.aiming = aim;
                            if (weapon_slot as usize) < 4
                                && weapon_slot as usize != p.loadout.active_index
                            {
                                p.loadout.switch_to(weapon_slot as usize);
                            }
                            let prev_jump = p.pending_input.map(|i| i.jump).unwrap_or(false);
                            p.pending_input = Some(MovementStepInput {
                                move_x,
                                move_y,
                                yaw: p.yaw,
                                sprint,
                                aim,
                                jump: jump || prev_jump,
                            });
                        }
                    }
                    ClientWsMessage::PlayerJump => {
                        if let Some(p) = room.players.get_mut(&student_id) {
                            let existing = p.pending_input.unwrap_or(MovementStepInput {
                                move_x: 0.0,
                                move_y: 0.0,
                                yaw: p.yaw,
                                sprint: false,
                                aim: p.aiming,
                                jump: false,
                            });
                            p.pending_input = Some(MovementStepInput {
                                jump: true,
                                ..existing
                            });
                        }
                    }
                    ClientWsMessage::PlayerAim { aiming } => {
                        if let Some(p) = room.players.get_mut(&student_id) {
                            p.aiming = aiming;
                        }
                    }
                    ClientWsMessage::PlayerReload => {
                        if let Some(p) = room.players.get_mut(&student_id) {
                            p.loadout.active_mut().start_reload();
                        }
                    }
                    ClientWsMessage::RoomReady { ready } => {
                        if let Some(p) = room.players.get_mut(&student_id) {
                            p.ready = ready;
                        }
                        let ready_count = room.players.values().filter(|p| p.ready).count();
                        if room.status == MatchState::Waiting
                            && ready_count >= room.min_players as usize
                            && room.players.len() >= room.min_players as usize
                        {
                            room.start_countdown(DEFAULT_COUNTDOWN_SECS);
                        }
                    }
                    ClientWsMessage::RoomLeave => {
                        if room.players.remove(&student_id).is_some() {
                            room.broadcast(&ServerWsMessage::PlayerLeft {
                                student_id,
                                reason: "Player left the match".to_string(),
                            });
                        }
                    }
                    ClientWsMessage::PlayerHeartbeat { .. } => {}
                    ClientWsMessage::PlayerShoot {
                        seq: _,
                        origin,
                        dir,
                        weapon_slot,
                        aiming,
                    } => {
                        if room.status == MatchState::InProgress {
                            suspicious_note = self.process_authoritative_shot(
                                &mut room,
                                student_id,
                                origin,
                                dir,
                                weapon_slot,
                                aiming,
                            );
                        }
                    }
                }
            }
        }

        if let Some((event_type, details)) = suspicious_note {
            let _ = sqlx::query(
                r#"
                INSERT INTO suspicious_events (student_id, room_id, event_type, severity, details)
                VALUES ($1, $2, $3, 'LOW', $4)
                "#,
            )
            .bind(student_id)
            .bind(room_id)
            .bind(event_type)
            .bind(details)
            .execute(&self.pool)
            .await;
        }
    }

    fn process_authoritative_shot(
        &self,
        room: &mut GameRoomRuntime,
        shooter_id: Uuid,
        origin: [f32; 3],
        dir: [f32; 3],
        weapon_slot: u8,
        aiming: bool,
    ) -> Option<(&'static str, serde_json::Value)> {
        if !origin.iter().all(|v| v.is_finite()) || !dir.iter().all(|v| v.is_finite()) {
            return Some(("INVALID_SHOT_COORDS", serde_json::json!({})));
        }

        let dir_len_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
        if dir_len_sq < 1e-4 {
            return None;
        }
        let inv_len = 1.0 / dir_len_sq.sqrt();
        let norm_dir = [dir[0] * inv_len, dir[1] * inv_len, dir[2] * inv_len];

        let (shooter_pos, shooter_name, shot_counter, spec) = {
            let Some(shooter) = room.players.get_mut(&shooter_id) else {
                return None;
            };
            if !shooter.health.alive {
                return None;
            }
            if (weapon_slot as usize) < 4 && weapon_slot as usize != shooter.loadout.active_index {
                shooter.loadout.switch_to(weapon_slot as usize);
            }
            shooter.aiming = aiming;

            let dx = origin[0] - shooter.movement.pos[0];
            let dy = origin[1] - (shooter.movement.pos[1] + 1.5);
            let dz = origin[2] - shooter.movement.pos[2];
            if dx * dx + dy * dy + dz * dz > 7.5 * 7.5 {
                return Some((
                    "ABNORMAL_SHOT_ORIGIN",
                    serde_json::json!({ "origin": origin, "server_pos": shooter.movement.pos }),
                ));
            }

            match shooter.loadout.active_mut().try_fire() {
                Ok(spec) => {
                    shooter.shot_counter = shooter.shot_counter.wrapping_add(1);
                    (
                        shooter.movement.pos,
                        shooter.full_name.clone(),
                        shooter.shot_counter,
                        spec,
                    )
                }
                Err(FireRejectReason::Cooldown) => {
                    shooter.invalid_fire_count += 1;
                    if shooter.invalid_fire_count >= 15 {
                        shooter.invalid_fire_count = 0;
                        return Some((
                            "ABNORMAL_FIRE_RATE",
                            serde_json::json!({ "weapon": shooter.loadout.active().weapon_id }),
                        ));
                    }
                    return None;
                }
                Err(FireRejectReason::EmptyMagazine | FireRejectReason::Reloading) => {
                    return None;
                }
            }
        };

        let muzzle = [shooter_pos[0], shooter_pos[1] + 1.35, shooter_pos[2]];
        let spread = if aiming {
            spec.spread_ads
        } else {
            spec.spread_hip
        };

        let up_ref = if norm_dir[1].abs() < 0.95 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let right = normalize3(cross3(norm_dir, up_ref));
        let up = cross3(right, norm_dir);

        let mut score_dirty = false;

        for pellet in 0..spec.pellets {
            let (sx, sy) = deterministic_spread_pair(
                shot_counter
                    .wrapping_mul(31)
                    .wrapping_add(pellet as u64 + 1),
            );
            let pellet_dir = normalize3([
                norm_dir[0] + right[0] * (sx * spread) + up[0] * (sy * spread),
                norm_dir[1] + right[1] * (sx * spread) + up[1] * (sy * spread),
                norm_dir[2] + right[2] * (sx * spread) + up[2] * (sy * spread),
            ]);

            let wall_dist = raycast_arena(origin, pellet_dir, spec.range_meters, &self.arena_boxes)
                .unwrap_or(spec.range_meters);

            let mut closest_target: Option<(Uuid, f32, HitZone)> = None;
            for (tid, target) in &room.players {
                if *tid == shooter_id || !target.health.alive {
                    continue;
                }
                let max_d = closest_target.map(|c| c.1).unwrap_or(wall_dist);
                if let Some((d, zone)) =
                    raycast_combatant_hitbox(origin, pellet_dir, target.movement.pos, max_d)
                {
                    if d > 1.0 {
                        closest_target = Some((*tid, d, zone));
                    }
                }
            }

            if let Some((victim_id, hit_dist, zone)) = closest_target {
                let hit_pt = [
                    origin[0] + pellet_dir[0] * hit_dist,
                    origin[1] + pellet_dir[1] * hit_dist,
                    origin[2] + pellet_dir[2] * hit_dist,
                ];
                room.broadcast(&ServerWsMessage::PlayerShot {
                    shooter_id,
                    weapon_id: spec.id,
                    start: muzzle,
                    end: hit_pt,
                    hit_target: true,
                });

                let dmg = spec.damage_for_zone(zone);
                let is_head = zone == HitZone::Head;
                let mut assist_ids = Vec::new();
                let mut outcome_opt = None;
                let mut victim_name = String::new();
                let mut victim_deaths = 0;
                let mut victim_kills = 0;
                let mut victim_score = 0;

                if let Some(victim) = room.players.get_mut(&victim_id) {
                    victim.damage_contributors.insert(shooter_id, Instant::now());
                    if let Some(outcome) = victim.health.apply_damage(dmg, is_head) {
                        victim_name = victim.full_name.clone();
                        victim_deaths = victim.health.deaths;
                        victim_kills = victim.health.eliminations;
                        victim_score = victim.health.score;
                        if outcome.eliminated {
                            victim.health.respawn_timer = 3.5;
                            let now = Instant::now();
                            assist_ids = victim
                                .damage_contributors
                                .iter()
                                .filter(|(aid, ts)| {
                                    **aid != shooter_id && now.duration_since(**ts).as_secs() <= 10
                                })
                                .map(|(aid, _)| *aid)
                                .collect();
                            victim.damage_contributors.clear();
                        }
                        outcome_opt = Some(outcome);
                    }
                }

                if let Some(outcome) = outcome_opt {
                    room.broadcast(&ServerWsMessage::PlayerDamaged {
                        target_id: victim_id,
                        attacker_id: shooter_id,
                        damage: outcome.damage_applied,
                        remaining_hp: outcome.remaining_hp,
                        headshot: is_head,
                    });

                    if outcome.eliminated {
                        score_dirty = true;
                        let mut attacker_kills = 0;
                        let mut attacker_deaths = 0;
                        let mut attacker_assists = 0;
                        let mut attacker_score = 0;

                        if let Some(attacker) = room.players.get_mut(&shooter_id) {
                            attacker.health.eliminations += 1;
                            attacker.health.score += outcome.points_awarded as i64;
                            attacker_kills = attacker.health.eliminations;
                            attacker_deaths = attacker.health.deaths;
                            attacker_assists = attacker.assists;
                            attacker_score = attacker.health.score;
                        }

                        room.broadcast(&ServerWsMessage::PlayerEliminated {
                            victim_id,
                            victim_name,
                            attacker_id: shooter_id,
                            attacker_name: shooter_name.clone(),
                            weapon_id: spec.id,
                            headshot: is_head,
                            points_awarded: outcome.points_awarded,
                        });
                        room.broadcast(&ServerWsMessage::ScoreUpdated {
                            student_id: shooter_id,
                            kills: attacker_kills,
                            deaths: attacker_deaths,
                            assists: attacker_assists,
                            score: attacker_score,
                        });
                        room.broadcast(&ServerWsMessage::ScoreUpdated {
                            student_id: victim_id,
                            kills: victim_kills,
                            deaths: victim_deaths,
                            assists: 0,
                            score: victim_score,
                        });

                        for aid in assist_ids {
                            if let Some(assister) = room.players.get_mut(&aid) {
                                assister.assists += 1;
                                assister.health.score += 25;
                                let msg = ServerWsMessage::ScoreUpdated {
                                    student_id: aid,
                                    kills: assister.health.eliminations,
                                    deaths: assister.health.deaths,
                                    assists: assister.assists,
                                    score: assister.health.score,
                                };
                                room.broadcast(&msg);
                            }
                        }
                    }
                }
            } else {
                let end_pt = [
                    origin[0] + pellet_dir[0] * wall_dist,
                    origin[1] + pellet_dir[1] * wall_dist,
                    origin[2] + pellet_dir[2] * wall_dist,
                ];
                room.broadcast(&ServerWsMessage::PlayerShot {
                    shooter_id,
                    weapon_id: spec.id,
                    start: muzzle,
                    end: end_pt,
                    hit_target: false,
                });
            }
        }

        if score_dirty {
            let entries = room.leaderboard_rows();
            room.broadcast(&ServerWsMessage::LeaderboardUpdated { entries });
        }

        None
    }
}

fn generate_room_code() -> String {
    let mut rng = rand::rng();
    let suffix: String = (0..4)
        .map(|_| {
            let idx = rng.random_range(0..ROOM_CODE_CHARS.len());
            ROOM_CODE_CHARS[idx] as char
        })
        .collect();
    format!("SBA{suffix}")
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len_sq = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if len_sq < 1e-8 {
        [0.0, 0.0, -1.0]
    } else {
        let inv = 1.0 / len_sq.sqrt();
        [v[0] * inv, v[1] * inv, v[2] * inv]
    }
}
