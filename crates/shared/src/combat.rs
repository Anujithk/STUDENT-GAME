use serde::{Deserialize, Serialize};

use crate::ArenaBoxCollider;

pub const DEFAULT_MAX_HEALTH: i32 = 100;
pub const DEFAULT_ELIMINATION_POINTS: i32 = 100;
pub const DEFAULT_HEADSHOT_BONUS: i32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponId {
    AssaultRifle = 0,
    Shotgun = 1,
    SubmachineGun = 2,
    SniperRifle = 3,
}

impl WeaponId {
    pub const ALL: [WeaponId; 4] = [
        WeaponId::AssaultRifle,
        WeaponId::Shotgun,
        WeaponId::SubmachineGun,
        WeaponId::SniperRifle,
    ];

    pub fn from_index(idx: usize) -> Option<Self> {
        Self::ALL.get(idx).copied()
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn spec(self) -> WeaponSpec {
        match self {
            WeaponId::AssaultRifle => WeaponSpec {
                id: WeaponId::AssaultRifle,
                name: "Assault Rifle",
                short_code: "AR-24",
                damage: 24,
                pellets: 1,
                fire_rate_rpm: 600.0,
                reload_time_secs: 2.0,
                magazine_capacity: 30,
                max_ammo: 120,
                range_meters: 95.0,
                recoil_pitch: 0.022,
                recoil_yaw: 0.008,
                spread_hip: 0.022,
                spread_ads: 0.006,
                headshot_multiplier: 1.75,
                automatic: true,
            },
            WeaponId::Shotgun => WeaponSpec {
                id: WeaponId::Shotgun,
                name: "Shotgun",
                short_code: "SG-12",
                damage: 14,
                pellets: 8,
                fire_rate_rpm: 75.0,
                reload_time_secs: 2.4,
                magazine_capacity: 8,
                max_ammo: 32,
                range_meters: 30.0,
                recoil_pitch: 0.068,
                recoil_yaw: 0.020,
                spread_hip: 0.075,
                spread_ads: 0.048,
                headshot_multiplier: 1.5,
                automatic: false,
            },
            WeaponId::SubmachineGun => WeaponSpec {
                id: WeaponId::SubmachineGun,
                name: "Submachine Gun",
                short_code: "SMG-9",
                damage: 16,
                pellets: 1,
                fire_rate_rpm: 850.0,
                reload_time_secs: 1.6,
                magazine_capacity: 35,
                max_ammo: 140,
                range_meters: 55.0,
                recoil_pitch: 0.016,
                recoil_yaw: 0.012,
                spread_hip: 0.032,
                spread_ads: 0.012,
                headshot_multiplier: 1.5,
                automatic: true,
            },
            WeaponId::SniperRifle => WeaponSpec {
                id: WeaponId::SniperRifle,
                name: "Sniper Rifle",
                short_code: "SR-50",
                damage: 75,
                pellets: 1,
                fire_rate_rpm: 48.0,
                reload_time_secs: 2.8,
                magazine_capacity: 5,
                max_ammo: 20,
                range_meters: 160.0,
                recoil_pitch: 0.095,
                recoil_yaw: 0.014,
                spread_hip: 0.055,
                spread_ads: 0.001,
                headshot_multiplier: 2.0,
                automatic: false,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeaponSpec {
    pub id: WeaponId,
    pub name: &'static str,
    pub short_code: &'static str,
    pub damage: i32,
    pub pellets: u8,
    pub fire_rate_rpm: f32,
    pub reload_time_secs: f32,
    pub magazine_capacity: u16,
    pub max_ammo: u16,
    pub range_meters: f32,
    pub recoil_pitch: f32,
    pub recoil_yaw: f32,
    pub spread_hip: f32,
    pub spread_ads: f32,
    pub headshot_multiplier: f32,
    pub automatic: bool,
}

impl WeaponSpec {
    pub fn fire_interval_secs(&self) -> f32 {
        60.0 / self.fire_rate_rpm.max(1.0)
    }

    pub fn damage_for_zone(&self, zone: HitZone) -> i32 {
        match zone {
            HitZone::Body => self.damage,
            HitZone::Head => ((self.damage as f32) * self.headshot_multiplier).round() as i32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitZone {
    Body,
    Head,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponSlotState {
    pub weapon_id: WeaponId,
    pub mag_ammo: u16,
    pub reserve_ammo: u16,
    pub reloading_remaining: f32,
    pub fire_cooldown: f32,
}

impl WeaponSlotState {
    pub fn new(weapon_id: WeaponId) -> Self {
        let spec = weapon_id.spec();
        Self {
            weapon_id,
            mag_ammo: spec.magazine_capacity,
            reserve_ammo: spec.max_ammo,
            reloading_remaining: 0.0,
            fire_cooldown: 0.0,
        }
    }

    pub fn is_reloading(&self) -> bool {
        self.reloading_remaining > 0.0
    }

    pub fn spec(&self) -> WeaponSpec {
        self.weapon_id.spec()
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        if self.fire_cooldown > 0.0 {
            self.fire_cooldown = (self.fire_cooldown - dt).max(0.0);
        }
        if self.reloading_remaining > 0.0 {
            self.reloading_remaining = (self.reloading_remaining - dt).max(0.0);
            if self.reloading_remaining == 0.0 {
                self.finish_reload();
                return true;
            }
        }
        false
    }

    pub fn try_fire(&mut self) -> Result<WeaponSpec, FireRejectReason> {
        if self.is_reloading() {
            return Err(FireRejectReason::Reloading);
        }
        if self.fire_cooldown > 0.0 {
            return Err(FireRejectReason::Cooldown);
        }
        if self.mag_ammo == 0 {
            return Err(FireRejectReason::EmptyMagazine);
        }
        let spec = self.spec();
        self.mag_ammo -= 1;
        self.fire_cooldown = spec.fire_interval_secs();
        Ok(spec)
    }

    pub fn start_reload(&mut self) -> bool {
        let spec = self.spec();
        if self.is_reloading() || self.mag_ammo >= spec.magazine_capacity || self.reserve_ammo == 0 {
            return false;
        }
        self.reloading_remaining = spec.reload_time_secs;
        true
    }

    pub fn cancel_reload(&mut self) {
        self.reloading_remaining = 0.0;
    }

    pub fn finish_reload(&mut self) {
        let spec = self.spec();
        let needed = spec.magazine_capacity.saturating_sub(self.mag_ammo);
        let transfer = needed.min(self.reserve_ammo);
        self.mag_ammo += transfer;
        self.reserve_ammo -= transfer;
        self.reloading_remaining = 0.0;
    }

    pub fn refill_full(&mut self) {
        let spec = self.spec();
        self.mag_ammo = spec.magazine_capacity;
        self.reserve_ammo = spec.max_ammo;
        self.reloading_remaining = 0.0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireRejectReason {
    Reloading,
    Cooldown,
    EmptyMagazine,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponLoadout {
    pub slots: [WeaponSlotState; 4],
    pub active_index: usize,
}

impl Default for WeaponLoadout {
    fn default() -> Self {
        Self {
            slots: [
                WeaponSlotState::new(WeaponId::AssaultRifle),
                WeaponSlotState::new(WeaponId::Shotgun),
                WeaponSlotState::new(WeaponId::SubmachineGun),
                WeaponSlotState::new(WeaponId::SniperRifle),
            ],
            active_index: 0,
        }
    }
}

impl WeaponLoadout {
    pub fn active(&self) -> &WeaponSlotState {
        &self.slots[self.active_index.min(3)]
    }

    pub fn active_mut(&mut self) -> &mut WeaponSlotState {
        let idx = self.active_index.min(3);
        &mut self.slots[idx]
    }

    pub fn switch_to(&mut self, index: usize) -> bool {
        if index >= 4 || index == self.active_index {
            return false;
        }
        self.active_mut().cancel_reload();
        self.active_index = index;
        true
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        let mut completed = false;
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if i == self.active_index {
                completed |= slot.tick(dt);
            } else if slot.fire_cooldown > 0.0 {
                slot.fire_cooldown = (slot.fire_cooldown - dt).max(0.0);
            }
        }
        completed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageOutcome {
    pub damage_applied: i32,
    pub remaining_hp: i32,
    pub eliminated: bool,
    pub headshot: bool,
    pub points_awarded: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthState {
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub eliminations: u32,
    pub deaths: u32,
    pub score: i64,
    pub respawn_timer: f32,
}

impl Default for HealthState {
    fn default() -> Self {
        Self {
            hp: DEFAULT_MAX_HEALTH,
            max_hp: DEFAULT_MAX_HEALTH,
            alive: true,
            eliminations: 0,
            deaths: 0,
            score: 0,
            respawn_timer: 0.0,
        }
    }
}

impl HealthState {
    /// Applies validated damage while preventing duplicate eliminations on an already dead target.
    pub fn apply_damage(&mut self, raw_damage: i32, headshot: bool) -> Option<DamageOutcome> {
        if !self.alive || raw_damage <= 0 {
            return None;
        }
        let applied = raw_damage.min(self.hp);
        self.hp = (self.hp - applied).max(0);
        let eliminated = self.hp == 0;
        let mut points_awarded = 0;
        if eliminated {
            self.alive = false;
            self.deaths += 1;
            points_awarded = DEFAULT_ELIMINATION_POINTS
                + if headshot { DEFAULT_HEADSHOT_BONUS } else { 0 };
        }
        Some(DamageOutcome {
            damage_applied: applied,
            remaining_hp: self.hp,
            eliminated,
            headshot,
            points_awarded,
        })
    }

    pub fn respawn(&mut self) {
        self.hp = self.max_hp;
        self.alive = true;
        self.respawn_timer = 0.0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitboxAabb {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl HitboxAabb {
    pub fn body_for_player_pos(pos: [f32; 3]) -> Self {
        Self {
            min: [pos[0] - 0.38, pos[1] + 0.05, pos[2] - 0.38],
            max: [pos[0] + 0.38, pos[1] + 1.42, pos[2] + 0.38],
        }
    }

    pub fn head_for_player_pos(pos: [f32; 3]) -> Self {
        Self {
            min: [pos[0] - 0.22, pos[1] + 1.42, pos[2] - 0.22],
            max: [pos[0] + 0.22, pos[1] + 1.84, pos[2] + 0.22],
        }
    }
}

/// Slab-method ray-vs-AABB intersection returning distance `t >= 0.0` within `max_distance`.
pub fn ray_intersects_aabb(
    origin: [f32; 3],
    dir: [f32; 3],
    min: [f32; 3],
    max: [f32; 3],
    max_distance: f32,
) -> Option<f32> {
    let mut t_min = 0.0_f32;
    let mut t_max = max_distance;

    for axis in 0..3 {
        let d = dir[axis];
        let o = origin[axis];
        if d.abs() < 1e-6 {
            if o < min[axis] || o > max[axis] {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (min[axis] - o) * inv;
            let mut t2 = (max[axis] - o) * inv;
            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
    }

    if t_min >= 0.0 && t_min <= max_distance {
        Some(t_min)
    } else {
        None
    }
}

/// Finds closest solid arena wall/structure intersection along a hitscan ray.
pub fn raycast_arena(
    origin: [f32; 3],
    dir: [f32; 3],
    max_distance: f32,
    boxes: &[ArenaBoxCollider],
) -> Option<f32> {
    let mut closest: Option<f32> = None;
    for b in boxes {
        if let Some(t) = ray_intersects_aabb(origin, dir, b.min(), b.max(), max_distance) {
            closest = Some(match closest {
                Some(prev) => prev.min(t),
                None => t,
            });
        }
    }
    closest
}

/// Checks whether a ray hits a combatant's head or body hitbox before `max_distance`.
pub fn raycast_combatant_hitbox(
    origin: [f32; 3],
    dir: [f32; 3],
    combatant_pos: [f32; 3],
    max_distance: f32,
) -> Option<(f32, HitZone)> {
    let head = HitboxAabb::head_for_player_pos(combatant_pos);
    let body = HitboxAabb::body_for_player_pos(combatant_pos);

    let head_hit = ray_intersects_aabb(origin, dir, head.min, head.max, max_distance)
        .map(|t| (t, HitZone::Head));
    let body_hit = ray_intersects_aabb(origin, dir, body.min, body.max, max_distance)
        .map(|t| (t, HitZone::Body));

    match (head_hit, body_hit) {
        (Some(h), Some(b)) => Some(if h.0 <= b.0 { h } else { b }),
        (Some(h), None) => Some(h),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// Deterministic pseudo-random spread offset in `[-1.0, 1.0]` from shot index & time seed.
pub fn deterministic_spread_pair(seed: u64) -> (f32, f32) {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    let a = ((x & 0xFFFF) as f32 / 32767.5) - 1.0;
    let b = (((x >> 16) & 0xFFFF) as f32 / 32767.5) - 1.0;
    (a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campus_arena_boxes;

    #[test]
    fn four_weapons_have_valid_specs() {
        assert_eq!(WeaponId::ALL.len(), 4);
        for id in WeaponId::ALL {
            let s = id.spec();
            assert!(s.damage > 0);
            assert!(s.pellets >= 1);
            assert!(s.magazine_capacity > 0);
            assert!(s.max_ammo >= s.magazine_capacity);
            assert!(s.fire_interval_secs() > 0.0);
            assert!(s.damage_for_zone(HitZone::Head) > s.damage_for_zone(HitZone::Body));
        }
        assert_eq!(WeaponId::Shotgun.spec().pellets, 8);
        assert_eq!(WeaponId::SniperRifle.spec().damage_for_zone(HitZone::Head), 150);
    }

    #[test]
    fn ammo_fire_cooldown_and_reload_state_machine() {
        let mut slot = WeaponSlotState::new(WeaponId::SniperRifle);
        assert_eq!(slot.mag_ammo, 5);
        assert_eq!(slot.reserve_ammo, 20);

        // Fire first shot succeeds and sets cooldown
        assert!(slot.try_fire().is_ok());
        assert_eq!(slot.mag_ammo, 4);
        assert_eq!(slot.try_fire().unwrap_err(), FireRejectReason::Cooldown);

        // Tick past cooldown and drain magazine
        for _ in 0..4 {
            slot.tick(2.0);
            assert!(slot.try_fire().is_ok());
        }
        assert_eq!(slot.mag_ammo, 0);
        slot.tick(2.0);
        assert_eq!(slot.try_fire().unwrap_err(), FireRejectReason::EmptyMagazine);

        // Reload transfers from reserve after reload_time_secs
        assert!(slot.start_reload());
        assert_eq!(slot.try_fire().unwrap_err(), FireRejectReason::Reloading);
        assert!(!slot.tick(1.0));
        assert!(slot.tick(2.0));
        assert_eq!(slot.mag_ammo, 5);
        assert_eq!(slot.reserve_ammo, 15);
    }

    #[test]
    fn hitscan_respects_arena_walls_and_head_vs_body_hitboxes() {
        let boxes = campus_arena_boxes();
        // Central crate sits at (0.0, 0.85, 0.0) with half_extents (1.5, 0.85, 1.5)
        let wall_dist = raycast_arena([0.0, 1.0, 8.0], [0.0, 0.0, -1.0], 50.0, &boxes);
        assert!(wall_dist.is_some());
        let d = wall_dist.unwrap();
        assert!((d - 6.5).abs() < 0.05);

        // Target standing behind crate at z=-5 should be occluded by crate!
        let target_dist = raycast_combatant_hitbox([0.0, 1.0, 8.0], [0.0, 0.0, -1.0], [0.0, 0.0, -5.0], d);
        assert!(target_dist.is_none());

        // Headshot hit check
        let head_hit = raycast_combatant_hitbox([0.0, 1.65, 5.0], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0], 20.0);
        assert_eq!(head_hit.unwrap().1, HitZone::Head);

        // Body hit check
        let body_hit = raycast_combatant_hitbox([0.0, 0.95, 5.0], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0], 20.0);
        assert_eq!(body_hit.unwrap().1, HitZone::Body);
    }

    #[test]
    fn hundred_hp_damage_and_no_duplicate_elimination() {
        let mut health = HealthState::default();
        assert_eq!(health.hp, 100);
        assert!(health.alive);

        let hit1 = health.apply_damage(40, false).unwrap();
        assert_eq!(hit1.remaining_hp, 60);
        assert!(!hit1.eliminated);
        assert_eq!(hit1.points_awarded, 0);

        let hit2 = health.apply_damage(75, true).unwrap();
        assert_eq!(hit2.remaining_hp, 0);
        assert!(hit2.eliminated);
        assert_eq!(hit2.points_awarded, 150);
        assert!(!health.alive);
        assert_eq!(health.deaths, 1);

        // Duplicate shot on already eliminated combatant must be ignored
        assert!(health.apply_damage(50, false).is_none());

        health.respawn();
        assert_eq!(health.hp, 100);
        assert!(health.alive);
    }
}
