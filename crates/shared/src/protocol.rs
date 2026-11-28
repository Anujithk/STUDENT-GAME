use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CharacterMotionState, WeaponId};

pub const MAX_ROOM_PLAYERS: usize = 20;
pub const MIN_MATCH_PLAYERS: usize = 2;
pub const DEFAULT_COUNTDOWN_SECS: u32 = 30;
pub const DEFAULT_MATCH_DURATION_SECS: u32 = 600;
pub const SERVER_TICK_RATE_HZ: u32 = 20;
pub const TICK_DT_SECS: f32 = 1.0 / (SERVER_TICK_RATE_HZ as f32);
pub const MAX_WS_MESSAGE_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GameMode {
    SoloBattleRoyale,
    FreeForAll,
    TeamDeathmatch,
    SurvivalChallenge,
}

impl GameMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SoloBattleRoyale => "SOLO_BATTLE_ROYALE",
            Self::FreeForAll => "FREE_FOR_ALL",
            Self::TeamDeathmatch => "TEAM_DEATHMATCH",
            Self::SurvivalChallenge => "SURVIVAL_CHALLENGE",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::SoloBattleRoyale => "Solo Battle Royale",
            Self::FreeForAll => "Free For All",
            Self::TeamDeathmatch => "Team Deathmatch",
            Self::SurvivalChallenge => "Survival Challenge",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "SOLO_BATTLE_ROYALE" => Self::SoloBattleRoyale,
            "TEAM_DEATHMATCH" => Self::TeamDeathmatch,
            "SURVIVAL_CHALLENGE" => Self::SurvivalChallenge,
            _ => Self::FreeForAll,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchState {
    Waiting,
    Countdown,
    InProgress,
    Finished,
    Results,
}

impl MatchState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Waiting => "WAITING",
            Self::Countdown => "COUNTDOWN",
            Self::InProgress => "IN_PROGRESS",
            Self::Finished => "FINISHED",
            Self::Results => "RESULTS",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoomSummary {
    pub id: Uuid,
    pub room_code: String,
    pub name: String,
    pub game_mode: GameMode,
    pub max_players: u8,
    pub min_players: u8,
    pub joined_players: usize,
    pub match_duration_secs: u32,
    pub status: MatchState,
    pub countdown_remaining: Option<u32>,
    pub time_remaining_secs: Option<u32>,
    pub host_student_id: Option<Uuid>,
    pub host_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WaitingPlayerInfo {
    pub student_id: Uuid,
    pub full_name: String,
    pub branch_code: String,
    pub semester: String,
    pub ready: bool,
    pub connected: bool,
    pub kills: u32,
    pub deaths: u32,
    pub score: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomDetailResponse {
    pub room: RoomSummary,
    pub players: Vec<WaitingPlayerInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRoomRequest {
    pub name: String,
    pub game_mode: GameMode,
    pub max_players: Option<u8>,
    pub min_players: Option<u8>,
    pub match_duration_mins: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinRoomCodeRequest {
    pub room_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReplicatedPlayerState {
    pub student_id: Uuid,
    pub full_name: String,
    pub branch_code: String,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub motion_state: CharacterMotionState,
    pub aiming: bool,
    pub reloading: bool,
    pub weapon_id: WeaponId,
    pub mag_ammo: u16,
    pub reserve_ammo: u16,
    pub hp: i32,
    pub alive: bool,
    pub last_input_seq: u32,
    pub kills: u32,
    pub deaths: u32,
    pub score: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatchLeaderboardRow {
    pub rank: usize,
    pub student_id: Uuid,
    pub full_name: String,
    pub branch_code: String,
    pub semester: String,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub score: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ClientWsMessage {
    #[serde(rename = "player:input")]
    PlayerInput {
        seq: u32,
        move_x: f32,
        move_y: f32,
        yaw: f32,
        pitch: f32,
        sprint: bool,
        aim: bool,
        jump: bool,
        weapon_slot: u8,
    },
    #[serde(rename = "player:shoot")]
    PlayerShoot {
        seq: u32,
        origin: [f32; 3],
        dir: [f32; 3],
        weapon_slot: u8,
        aiming: bool,
    },
    #[serde(rename = "player:reload")]
    PlayerReload,
    #[serde(rename = "player:jump")]
    PlayerJump,
    #[serde(rename = "player:aim")]
    PlayerAim { aiming: bool },
    #[serde(rename = "room:ready")]
    RoomReady { ready: bool },
    #[serde(rename = "room:leave")]
    RoomLeave,
    #[serde(rename = "player:heartbeat")]
    PlayerHeartbeat { client_time_ms: u64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ServerWsMessage {
    #[serde(rename = "room:joined")]
    RoomJoined {
        room: RoomSummary,
        self_id: Uuid,
        players: Vec<WaitingPlayerInfo>,
    },
    #[serde(rename = "player:joined")]
    PlayerJoined { player: WaitingPlayerInfo },
    #[serde(rename = "player:left")]
    PlayerLeft { student_id: Uuid, reason: String },
    #[serde(rename = "player:state")]
    PlayerStateSnapshot {
        server_tick: u64,
        players: Vec<ReplicatedPlayerState>,
    },
    #[serde(rename = "game:countdown")]
    GameCountdown { seconds_remaining: u32 },
    #[serde(rename = "game:started")]
    GameStarted { duration_secs: u32 },
    #[serde(rename = "game:timer")]
    GameTimer { seconds_remaining: u32 },
    #[serde(rename = "player:shot")]
    PlayerShot {
        shooter_id: Uuid,
        weapon_id: WeaponId,
        start: [f32; 3],
        end: [f32; 3],
        hit_target: bool,
    },
    #[serde(rename = "player:damaged")]
    PlayerDamaged {
        target_id: Uuid,
        attacker_id: Uuid,
        damage: i32,
        remaining_hp: i32,
        headshot: bool,
    },
    #[serde(rename = "player:eliminated")]
    PlayerEliminated {
        victim_id: Uuid,
        victim_name: String,
        attacker_id: Uuid,
        attacker_name: String,
        weapon_id: WeaponId,
        headshot: bool,
        points_awarded: i32,
    },
    #[serde(rename = "score:updated")]
    ScoreUpdated {
        student_id: Uuid,
        kills: u32,
        deaths: u32,
        assists: u32,
        score: i64,
    },
    #[serde(rename = "leaderboard:updated")]
    LeaderboardUpdated { entries: Vec<MatchLeaderboardRow> },
    #[serde(rename = "game:finished")]
    GameFinished {
        winner_id: Option<Uuid>,
        winner_name: Option<String>,
    },
    #[serde(rename = "game:results")]
    GameResults { entries: Vec<MatchLeaderboardRow> },
    #[serde(rename = "error")]
    Error { code: String, message: String },
}
