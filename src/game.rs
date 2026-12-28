use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::boss::{Boss, Hit};
use crate::equipment::{
    FIRING_SPEED_FACTOR, HP_UNIT, MAX_WEAPON, Player, SHIELD_TIME, ShopUpgrade, WEAPON_NAMES,
};
use crate::input::Input;
use crate::profile::{MAX_WEAPON_LICENSES, Profile};
use crate::stage::{BossForm, STAGES, Stage};

pub const WIDTH: f32 = 540.0;
pub const HEIGHT: f32 = 760.0;
pub const HUD_HEIGHT: f32 = 66.0;
pub const PLAYER_RADIUS: f32 = 8.5;
pub const TITLE_RESTORE_BUTTON: Rect = Rect::new(117.0, 550.0, 306.0, 32.0);
pub const RESTORE_CANCEL_BUTTON: Rect = Rect::new(86.0, 358.0, 368.0, 43.0);
pub const RESTORE_ACCEPT_BUTTON: Rect = Rect::new(86.0, 408.0, 368.0, 43.0);
pub const PAUSE_RESUME_BUTTON: Rect = Rect::new(86.0, 336.0, 368.0, 40.0);
pub const PAUSE_TITLE_BUTTON: Rect = Rect::new(86.0, 384.0, 368.0, 40.0);

pub fn mode_button(index: usize) -> Rect {
    Rect::new(109.0, 420.0 + index as f32 * 42.0, 322.0, 37.0)
}

pub fn sector_button(index: usize) -> Rect {
    Rect::new(86.0, 200.0 + index as f32 * 36.0, 368.0, 32.0)
}

const START: Vec2 = vec2(WIDTH / 2.0, HEIGHT - 76.0);
pub const SIDE_LANE_WIDTH: f32 = 44.0;
const BOSS_ENTRY_DELAY: f32 = 1.8;
const SALVAGE_TIME: f32 = 6.0;
const RESPAWN_DELAY: f32 = 0.55;
const RESPAWN_INVULNERABILITY: f32 = 3.0;
const COIN_PICKUP_RADIUS: f32 = 20.0;
const UPGRADE_PICKUP_RADIUS: f32 = COIN_PICKUP_RADIUS * 1.5;
pub const DEATH_DRAMA_TIME: f32 = 2.4;
pub const CREDITS_MIN_TIME: f32 = 3.0;
const LASER_INTERVAL: f32 = 0.20;
const LASER_RADIUS: f32 = 4.0;
const MISSILE_INTERVAL: f32 = 1.15;
const RIVAL_ESCORT_INTERVAL: f32 = 12.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Title,
    Restore,
    SectorSelect,
    Playing,
    Paused,
    Salvage,
    Shop,
    Dying,
    Defeat,
    Victory,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Free,
    Expert,
}

impl Mode {
    pub const OPTIONS: [Self; 3] = [Self::Normal, Self::Free, Self::Expert];

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Partida normal",
            Self::Free => "Modo libre",
            Self::Expert => "Modo experto",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Bullet {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub fuse: Option<f32>,
    pub missile: bool,
}

impl Bullet {
    fn new(position: Vec2, velocity: Vec2, radius: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
            fuse: None,
            missile: false,
        }
    }

    fn in_bounds(&self) -> bool {
        (-28.0..=WIDTH + 28.0).contains(&self.position.x)
            && (HUD_HEIGHT - 32.0..=HEIGHT + 28.0).contains(&self.position.y)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Scout,
    Fragile,
    Armoured,
    Rammer,
    Battery,
    Volatile,
    Debris,
    Drifter,
    LifeCourier,
    Carrier,
}

pub struct Enemy {
    pub position: Vec2,
    pub radius: f32,
    pub hp: u16,
    pub flash: f32,
    pub kind: EnemyKind,
    pub death_timer: Option<f32>,
    origin_x: f32,
    age: f32,
    shot_delay: f32,
    hold_left: f32,
    shots_in_burst: u8,
    reward: Option<Loot>,
}

impl Enemy {
    fn new(kind: EnemyKind, position: Vec2, delay: f32, reward: Option<Loot>) -> Self {
        let (radius, hp) = match kind {
            EnemyKind::Scout => (15.0, 2 * HP_UNIT),
            EnemyKind::Fragile => (12.0, Profile::default().bullet_damage()),
            EnemyKind::Armoured => (21.0, 5 * HP_UNIT),
            EnemyKind::Rammer => (9.0, 2 * HP_UNIT),
            EnemyKind::Battery => (30.0, 12 * HP_UNIT),
            EnemyKind::Volatile => (23.0, 7 * HP_UNIT),
            EnemyKind::Debris => (21.0 + position.x.rem_euclid(9.0), 6 * HP_UNIT),
            EnemyKind::Drifter => (12.0, 2 * HP_UNIT),
            EnemyKind::LifeCourier => (13.0, 2 * HP_UNIT),
            EnemyKind::Carrier => (34.0, 16 * HP_UNIT),
        };
        Self {
            position,
            radius,
            hp,
            kind,
            reward,
            flash: 0.0,
            death_timer: None,
            origin_x: position.x,
            age: 0.0,
            shot_delay: delay,
            hold_left: 2.9,
            shots_in_burst: 0,
        }
    }

    pub(crate) fn rammer_at(position: Vec2) -> Self {
        Self::new(EnemyKind::Rammer, position, 0.0, None)
    }

    fn advance(&mut self, level: usize, target: Vec2, dt: f32, bullets: &mut Vec<Bullet>) {
        if self.hp == 0 {
            return;
        }
        self.age += dt;
        self.flash = (self.flash - dt).max(0.0);
        let speed = match self.kind {
            EnemyKind::Scout => 134.0,
            EnemyKind::Fragile => 140.0,
            EnemyKind::Armoured => 104.0,
            EnemyKind::Rammer => 203.0,
            EnemyKind::Battery => 87.0,
            EnemyKind::Volatile => 114.0,
            EnemyKind::Debris => 118.0,
            EnemyKind::Drifter => 152.0,
            EnemyKind::LifeCourier => 389.0,
            EnemyKind::Carrier => 78.0,
        };
        // Las lanzaderas mantienen la misma velocidad en todos los sectores.
        let level_bonus = if self.kind == EnemyKind::Carrier {
            0.0
        } else {
            10.0 * (level - 1) as f32
        };
        let holding =
            self.kind == EnemyKind::Battery && self.position.y >= 224.0 && self.hold_left > 0.0;
        if holding {
            self.hold_left = (self.hold_left - dt).max(0.0);
        } else {
            self.position.y += (speed + level_bonus) * dt;
        }
        if self.kind == EnemyKind::Rammer {
            if self.position.y < target.y {
                let max_step = (125.0 + level as f32 * 14.0) * dt;
                self.position.x += (target.x - self.position.x).clamp(-max_step, max_step);
            }
            return;
        }

        let drift = match self.kind {
            EnemyKind::Debris => Some((49.0, 1.15)),
            EnemyKind::Drifter => Some((25.0, 1.4)),
            EnemyKind::LifeCourier => Some((92.0, 2.8)),
            EnemyKind::Carrier => Some((30.0, 0.75)),
            _ => None,
        };
        if let Some((amplitude, frequency)) = drift {
            self.position.x = (self.origin_x + (self.age * frequency).sin() * amplitude)
                .clamp(self.radius, WIDTH - self.radius);
            return;
        }

        if self.kind != EnemyKind::Battery {
            self.position.x = self.origin_x + (self.age * 2.1).sin() * 28.0;
        } else if !holding {
            return;
        }

        self.shot_delay -= dt;
        let origin = self.position + vec2(0.0, self.radius * 0.85);
        if self.shot_delay <= 0.0 && origin.y + 16.0 < target.y && origin.y > HUD_HEIGHT {
            let aim = ((target.x - origin.x) / (target.y - origin.y).max(100.0)).atan() * 0.72;
            let speed = 180.0 + level as f32 * 12.0;
            let recovery = (2.62 - level as f32 * 0.16).max(1.40);
            let (fan, salvos, spacing, recovery, radius): (&[f32], u8, f32, f32, f32) = match self
                .kind
            {
                EnemyKind::Battery => (&[-0.34, -0.17, 0.0, 0.17, 0.34], 3, 0.13, 0.80, 6.0),
                EnemyKind::Armoured if level >= 2 => (&[-0.21, 0.0, 0.21], 2, 0.18, recovery, 5.0),
                EnemyKind::Armoured => (&[-0.15, 0.15], 2, 0.21, recovery, 5.0),
                EnemyKind::Scout if level >= 3 => (&[-0.12, 0.12], 2, 0.19, recovery, 5.0),
                _ => (&[0.0], 1, 0.0, recovery, 5.0),
            };
            for offset in fan {
                bullets.push(falling_bullet(origin, aim + offset, speed, radius));
            }
            self.shots_in_burst += 1;
            self.shot_delay = if self.shots_in_burst == salvos {
                self.shots_in_burst = 0;
                recovery
            } else {
                spacing
            };
        }
    }

    fn deploy(&mut self, target: Vec2, dt: f32) -> Option<Enemy> {
        if self.kind != EnemyKind::Carrier || self.hp == 0 || self.shots_in_burst >= 4 {
            return None;
        }
        let origin = self.position + vec2(0.0, 26.0);
        if self.position.y < HUD_HEIGHT + self.radius || origin.y + 16.0 >= target.y {
            return None;
        }
        self.shot_delay -= dt;
        if self.shot_delay > 0.0 {
            return None;
        }
        let side = if self.shots_in_burst.is_multiple_of(2) {
            -1.0
        } else {
            1.0
        };
        self.shots_in_burst += 1;
        self.shot_delay = 1.14;
        Some(Enemy::rammer_at(origin + vec2(side * 20.0, 0.0)))
    }
}

#[derive(Clone, Copy)]
pub enum Loot {
    Credits(u32),
    Weapon,
    Shield,
    Fuel,
}

pub struct Pickup {
    pub position: Vec2,
    pub loot: Loot,
    pub age: f32,
}

pub struct Burst {
    pub position: Vec2,
    pub elapsed: f32,
    pub size: f32,
    pub color: Color,
}

#[derive(Clone, Copy)]
pub struct Laser {
    pub origin: Vec2,
    pub end_y: f32,
}

#[derive(Default)]
pub struct FrameAudio {
    pub shot: bool,
    pub explosion: bool,
}

#[derive(Default)]
pub struct RunStats {
    pub coins: u32,
    pub upgrades: u32,
    pub enemies: u32,
    pub bosses: u32,
    pub lives_lost: u32,
    pub elapsed: f64,
}

pub struct Game {
    pub phase: Phase,
    pub mode: Mode,
    pub player: Player,
    pub level: usize,
    pub profile: Profile,
    campaign_profile: Option<Profile>,
    pub audio: FrameAudio,
    pub stats: RunStats,
    pub enemies: Vec<Enemy>,
    pub boss: Option<Boss>,
    pub shots: Vec<Bullet>,
    pub hostile: Vec<Bullet>,
    pub laser: Option<Laser>,
    pub pickups: Vec<Pickup>,
    pub bursts: Vec<Burst>,
    pub selected: usize,
    pub shop_next_level: usize,
    pub refuel_used: bool,
    pub restore_requested: bool,
    pub message: &'static str,
    pub message_time: f32,
    pub level_time: f32,
    pub salvage_left: f32,
    pub death_left: f32,
    pub credits_time: f32,
    laser_delay: f32,
    missile_delay: f32,
    spawned: usize,
    courier_wave: Option<usize>,
    spawn_delay: f32,
    boss_delay: f32,
    rival_escort_delay: f32,
    resume_phase: Phase,
}

impl Game {
    pub fn new(profile: Profile) -> Self {
        Self {
            phase: Phase::Title,
            mode: Mode::Normal,
            player: Player::new(START),
            level: 1,
            profile,
            campaign_profile: None,
            audio: FrameAudio::default(),
            stats: RunStats::default(),
            enemies: Vec::new(),
            boss: None,
            shots: Vec::new(),
            hostile: Vec::new(),
            laser: None,
            laser_delay: 0.0,
            missile_delay: 0.0,
            pickups: Vec::new(),
            bursts: Vec::new(),
            selected: 0,
            shop_next_level: 1,
            refuel_used: false,
            restore_requested: false,
            message: "",
            message_time: 0.0,
            level_time: 0.0,
            salvage_left: 0.0,
            death_left: 0.0,
            credits_time: 0.0,
            spawned: 0,
            courier_wave: None,
            spawn_delay: 0.9,
            boss_delay: BOSS_ENTRY_DELAY,
            rival_escort_delay: 6.0,
            resume_phase: Phase::Playing,
        }
    }

    pub fn update(&mut self, input: Input, dt: f32) {
        self.audio = FrameAudio::default();
        match self.phase {
            Phase::Title if input.restore || clicked(input, TITLE_RESTORE_BUTTON) => {
                self.phase = Phase::Restore;
                self.selected = 0;
                self.message = "";
            }
            Phase::Restore => self.update_restore(input),
            Phase::Title => self.update_title(input),
            Phase::SectorSelect => self.update_sector_select(input),
            Phase::Dying => {
                self.update_bursts(dt);
                self.death_left = (self.death_left - dt).max(0.0);
                if self.death_left == 0.0 {
                    self.phase = Phase::Defeat;
                }
            }
            Phase::Victory => {
                self.credits_time += dt;
                if self.credits_time >= CREDITS_MIN_TIME && (input.confirm || input.menu) {
                    *self = Self::new(self.profile_to_save());
                }
            }
            Phase::Defeat => {
                if input.menu {
                    *self = Self::new(self.profile_to_save());
                    return;
                }
                if input.confirm {
                    let mode = self.mode;
                    let level = self.level;
                    let campaign_profile = self.campaign_profile;
                    let fuel = self.player.fuel;
                    *self = Self::new(self.profile);
                    self.mode = mode;
                    self.campaign_profile = campaign_profile;
                    self.player.fuel = fuel;
                    if mode == Mode::Free {
                        self.phase = Phase::SectorSelect;
                        self.selected = level - 1;
                    } else {
                        self.open_shop(1);
                        self.selected = ShopUpgrade::ITEMS.len();
                    }
                }
            }
            Phase::Shop => {
                if input.menu {
                    *self = Self::new(self.profile_to_save());
                    return;
                }
                self.stats.elapsed += f64::from(dt);
                self.player.shield_time = (self.player.shield_time - dt).max(0.0);
                self.update_shop(input);
            }
            Phase::Paused => {
                self.selected = (self.selected as i32 + input.navigate).rem_euclid(2) as usize;
                if input.menu
                    || clicked(input, PAUSE_RESUME_BUTTON)
                    || (input.confirm && self.selected == 0)
                {
                    self.phase = self.resume_phase;
                } else if clicked(input, PAUSE_TITLE_BUTTON) || input.confirm {
                    *self = Self::new(self.profile_to_save());
                }
            }
            Phase::Playing | Phase::Salvage => {
                if input.menu {
                    self.resume_phase = self.phase;
                    self.laser = None;
                    self.phase = Phase::Paused;
                    self.selected = 0;
                } else {
                    self.update_flight(input, dt);
                }
            }
        }
    }

    pub fn profile_to_save(&self) -> Profile {
        self.campaign_profile.unwrap_or(self.profile)
    }

    fn update_title(&mut self, input: Input) {
        self.selected =
            (self.selected as i32 + input.navigate).rem_euclid(Mode::OPTIONS.len() as i32) as usize;
        if let Some(index) =
            (0..Mode::OPTIONS.len()).find(|&index| clicked(input, mode_button(index)))
        {
            self.selected = index;
        } else if !input.confirm {
            return;
        }

        self.mode = Mode::OPTIONS[self.selected];
        if self.mode == Mode::Free {
            self.campaign_profile = Some(self.profile);
            self.profile = Profile {
                weapon_licenses: MAX_WEAPON_LICENSES,
                ..Profile::default()
            };
            self.phase = Phase::SectorSelect;
            self.selected = 0;
        } else if self.profile.credits == 0 {
            self.start_level(1);
        } else {
            self.open_shop(1);
            self.selected = ShopUpgrade::ITEMS.len();
        }
    }

    fn update_sector_select(&mut self, input: Input) {
        if input.menu {
            *self = Self::new(self.profile_to_save());
            return;
        }
        self.selected =
            (self.selected as i32 + input.navigate).rem_euclid(STAGES.len() as i32) as usize;
        if let Some(index) = (0..STAGES.len()).find(|&index| clicked(input, sector_button(index))) {
            self.selected = index;
        } else if !input.confirm {
            return;
        }
        self.open_shop(self.selected + 1);
    }

    fn update_restore(&mut self, input: Input) {
        self.selected = (self.selected as i32 + input.navigate).rem_euclid(2) as usize;
        if input.menu
            || clicked(input, RESTORE_CANCEL_BUTTON)
            || (input.confirm && self.selected == 0)
        {
            self.phase = Phase::Title;
            self.selected = 0;
            self.message = "";
        } else if clicked(input, RESTORE_ACCEPT_BUTTON) || (input.confirm && self.selected == 1) {
            self.restore_requested = true;
        }
    }

    pub fn finish_restore(&mut self, saved: bool) {
        self.restore_requested = false;
        if saved {
            *self = Self::new(Profile::default());
            self.message = "Progreso restaurado";
        } else {
            self.message = "No se pudo restaurar el progreso";
        }
    }

    fn start_level(&mut self, level: usize) {
        self.level = level;
        self.phase = Phase::Playing;
        self.level_time = 0.0;
        self.spawned = 0;
        self.courier_wave = (level >= 3 && rand::gen_range(0, 100) < 38)
            .then(|| rand::gen_range(self.stage().wave_size / 4, self.stage().wave_size * 3 / 4));
        self.spawn_delay = 0.95;
        self.boss_delay = BOSS_ENTRY_DELAY;
        self.rival_escort_delay = 6.0;
        self.player.start_sector(START);
        self.laser = None;
        self.laser_delay = 0.0;
        self.missile_delay = 0.0;
        self.shots.clear();
        self.hostile.clear();
        self.enemies.clear();
        self.boss = None;
        self.pickups.clear();
        self.bursts.clear();
        self.message_time = 0.0;
    }

    fn open_shop(&mut self, next_level: usize) {
        self.phase = Phase::Shop;
        self.shop_next_level = next_level;
        self.selected = 0;
        self.refuel_used = false;
        self.message = "";
    }

    fn update_shop(&mut self, input: Input) {
        let entries = ShopUpgrade::ITEMS.len() + 1;
        self.selected = (self.selected as i32 + input.navigate).rem_euclid(entries as i32) as usize;
        if !input.confirm {
            return;
        }
        let Some(&upgrade) = ShopUpgrade::ITEMS.get(self.selected) else {
            self.start_level(self.shop_next_level);
            return;
        };
        if self.mode == Mode::Free && matches!(upgrade, ShopUpgrade::WeaponLicense) {
            self.player.weapon = (self.player.weapon + 1) % (MAX_WEAPON + 1);
            self.message = "Arma de vuelo seleccionada";
            return;
        }
        let price = if self.mode == Mode::Free {
            0
        } else {
            upgrade.price(&self.profile)
        };
        self.message = if let Some(reason) =
            upgrade.unavailable(&self.profile, &self.player, self.refuel_used)
        {
            reason
        } else if self.profile.credits < price {
            "No tienes suficientes monedas"
        } else {
            self.profile.credits -= price;
            upgrade.apply(&mut self.profile, &mut self.player);
            if !matches!(upgrade, ShopUpgrade::Refuel) {
                self.stats.upgrades += 1;
            }
            if matches!(upgrade, ShopUpgrade::Refuel) {
                self.refuel_used = self.mode != Mode::Free;
                "Medio depósito recargado"
            } else if matches!(upgrade, ShopUpgrade::WeaponLicense) {
                "Nivel desbloqueado: recoge un arma en vuelo"
            } else {
                "Mejora instalada"
            }
        };
    }

    pub fn stage(&self) -> &'static Stage {
        &STAGES[self.level - 1]
    }

    fn update_flight(&mut self, input: Input, dt: f32) {
        self.stats.elapsed += f64::from(dt);
        self.update_bursts(dt);
        self.message_time = (self.message_time - dt).max(0.0);
        let previous_position = self.player.position;
        let shield_at_start = self.player.shield_time > 0.0;
        self.move_player(input, dt);
        self.update_pickups(dt);

        if self.phase == Phase::Salvage {
            self.salvage_left -= dt;
            if self.salvage_left <= 0.0 {
                if self.level < STAGES.len() {
                    self.open_shop(self.level + 1);
                } else {
                    self.phase = Phase::Victory;
                    self.credits_time = 0.0;
                }
            }
            return;
        }

        self.level_time += dt;
        self.update_wave(dt);
        self.update_attack(input.fire, dt);
        self.update_shots(dt);
        if self.phase == Phase::Playing {
            self.update_hazards(previous_position, dt, shield_at_start);
        }
    }

    fn move_player(&mut self, input: Input, dt: f32) {
        self.player.shot_delay = (self.player.shot_delay - dt).max(0.0);
        // La protección y el movimiento empiezan cuando reaparece la nave, no durante la explosión.
        let active_dt = (dt - self.player.respawn).max(0.0);
        self.player.respawn = (self.player.respawn - dt).max(0.0);
        self.player.shield_time = (self.player.shield_time - dt).max(0.0);
        self.player.boosting = false;
        if self.player.respawn > 0.0 {
            return;
        }
        self.player.invulnerable = (self.player.invulnerable - active_dt).max(0.0);
        let mut travel = self
            .player
            .travel(input.movement, input.boost, active_dt, &self.profile);
        if self.phase == Phase::Playing && input.fire {
            travel *= FIRING_SPEED_FACTOR;
        }
        let margin = self.boss.as_ref().map_or(0.0, Boss::arena_margin) + 20.0;
        self.player.position = (self.player.position + travel).clamp(
            vec2(margin, HUD_HEIGHT + 22.0),
            vec2(WIDTH - margin, HEIGHT - 23.0),
        );
    }

    fn update_attack(&mut self, held: bool, dt: f32) {
        self.laser_delay = (self.laser_delay - dt).max(0.0);
        self.missile_delay = (self.missile_delay - dt).max(0.0);
        if !held || self.player.respawn > 0.0 {
            self.laser = None;
            return;
        }
        let origin = self.player.position - vec2(0.0, 17.0);
        if self.player.shot_delay == 0.0 {
            self.fire();
        }
        if self.player.weapon >= 3 {
            self.update_laser(origin);
        } else {
            self.laser = None;
        }
        if self.player.weapon >= 5 && self.missile_delay == 0.0 {
            for offset in [-21.0, 21.0] {
                let mut missile = Bullet::new(origin + vec2(offset, 10.0), vec2(0.0, -420.0), 6.0);
                missile.missile = true;
                self.shots.push(missile);
            }
            self.audio.shot = true;
            self.missile_delay = MISSILE_INTERVAL;
        }
    }

    fn fire(&mut self) {
        self.player.shot_delay = self.profile.shot_interval();
        self.audio.shot = true;
        let origin = self.player.position - vec2(0.0, 17.0);
        let forward = vec2(0.0, -610.0);

        if self.player.weapon == 0 {
            self.shots.push(Bullet::new(origin, forward, 4.0));
            return;
        }
        let barrels: &[f32] = if self.player.weapon == MAX_WEAPON {
            &[-18.0, -6.0, 6.0, 18.0]
        } else {
            &[-9.0, 9.0]
        };
        for &offset in barrels {
            self.shots
                .push(Bullet::new(origin + vec2(offset, 4.0), forward, 3.5));
        }
        if self.player.weapon >= 2 {
            let spread = if self.player.weapon >= 4 {
                285.0
            } else {
                145.0
            };
            for side in [-1.0, 1.0] {
                self.shots
                    .push(Bullet::new(origin, vec2(side * spread, -570.0), 3.0));
            }
        }
    }

    fn update_laser(&mut self, origin: Vec2) {
        let enemy_hit = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, enemy)| enemy.hp > 0 || enemy.death_timer.is_some())
            .filter_map(|(index, enemy)| {
                laser_contact_y(origin, enemy.position, enemy.radius).map(|y| (index, y))
            })
            .max_by(|(_, a), (_, b)| a.total_cmp(b));
        let boss_hit_y = self
            .boss
            .as_ref()
            .and_then(|boss| boss.laser_contact_y(origin))
            .filter(|&y| enemy_hit.is_none_or(|(_, enemy_y)| y > enemy_y));

        self.laser = Some(Laser {
            origin,
            end_y: boss_hit_y
                .or_else(|| enemy_hit.map(|(_, y)| y))
                .unwrap_or(HUD_HEIGHT),
        });
        if self.laser_delay > 0.0 {
            return;
        }
        self.laser_delay = LASER_INTERVAL;
        let damage = self.profile.bullet_damage() / 3;
        if boss_hit_y.is_some()
            && let Some(boss) = &mut self.boss
        {
            // Una vez elegido el jefe, se mantienen las reglas de sus puntos débiles.
            let beam = Bullet::new(vec2(origin.x, HUD_HEIGHT), Vec2::ZERO, LASER_RADIUS);
            boss_hit(
                boss,
                origin,
                &beam,
                damage,
                &mut self.bursts,
                &mut self.audio,
            );
        } else if let Some((index, _)) = enemy_hit {
            let enemy = &mut self.enemies[index];
            if enemy.hp > 0 {
                enemy.hp = enemy.hp.saturating_sub(damage);
                enemy.flash = 0.13;
            }
        }
    }

    fn update_wave(&mut self, dt: f32) {
        let stage = self.stage();
        if self.spawned < stage.wave_size {
            self.spawn_delay -= dt;
            if self.spawn_delay <= 0.0 {
                self.spawn_enemy();
                self.spawn_delay += stage.spawn_interval;
            }
        } else if self.level_time >= stage.boss_after
            && self.enemies.is_empty()
            && self.boss.is_none()
        {
            self.boss_delay -= dt;
            if self.boss_delay <= 0.0 {
                self.boss = Some(Boss::new(stage));
                if matches!(stage.boss_form, BossForm::Colossus) {
                    self.hostile.clear();
                }
            }
        }

        let target = self.player.position;
        let level = self.level;
        let first_shot = self.hostile.len();
        let mut launched = Vec::new();
        for enemy in &mut self.enemies {
            enemy.advance(level, target, dt, &mut self.hostile);
            if let Some(ship) = enemy.deploy(target, dt) {
                launched.push(ship);
            }
        }
        self.enemies.extend(launched);
        self.enemies
            .retain(|enemy| enemy.position.y < HEIGHT + 36.0);

        if let Some(boss) = &mut self.boss {
            boss.advance(stage, target, dt, &mut self.hostile, &mut self.enemies);
            if boss.rival() {
                self.rival_escort_delay -= dt;
                if self.rival_escort_delay <= 0.0 {
                    for (x, reward) in [(WIDTH * 0.27, Loot::Weapon), (WIDTH * 0.73, Loot::Shield)]
                    {
                        self.enemies.push(Enemy::new(
                            EnemyKind::Fragile,
                            vec2(x, HUD_HEIGHT - 22.0),
                            1.5,
                            Some(reward),
                        ));
                    }
                    self.rival_escort_delay += RIVAL_ESCORT_INTERVAL;
                }
            }
        }
        if self.mode == Mode::Expert {
            add_second_salvo(&mut self.hostile, first_shot);
        }
    }

    fn spawn_enemy(&mut self) {
        const LANES: [usize; 20] = [4, 2, 6, 1, 5, 3, 7, 0, 4, 6, 2, 7, 1, 5, 0, 6, 3, 5, 2, 4];
        let index = self.spawned;
        let lane = (LANES[index % LANES.len()] + index / LANES.len() * 3) % 8;
        let x = 56.0 + lane as f32 * 61.0;
        let stage = self.stage();
        let kind = if stage
            .carrier_interval
            .is_some_and(|interval| index % interval == 9)
        {
            EnemyKind::Carrier
        } else if stage
            .battery_interval
            .is_some_and(|interval| index % interval == 2)
        {
            EnemyKind::Battery
        } else if stage
            .volatile_interval
            .is_some_and(|interval| index % interval == 3)
        {
            EnemyKind::Volatile
        } else if stage
            .rammer_interval
            .is_some_and(|interval| index % interval == 1)
        {
            EnemyKind::Rammer
        } else if self.level == 1 {
            match index % 6 {
                0 => EnemyKind::Scout,
                4 => EnemyKind::Armoured,
                _ => EnemyKind::Fragile,
            }
        } else if self.level == 2 {
            match index % 8 {
                2 | 6 => EnemyKind::Armoured,
                0 | 4 => EnemyKind::Scout,
                _ => EnemyKind::Fragile,
            }
        } else if index % 4 == 2 || index.is_multiple_of(4) {
            EnemyKind::Armoured
        } else {
            EnemyKind::Scout
        };
        // Seis de cada 28 enemigos llevan un objeto; las monedas son independientes.
        let reward = match index % 28 {
            0 | 11 | 22 => Some(Loot::Weapon),
            17 => Some(Loot::Shield),
            7 | 24 => Some(Loot::Fuel),
            _ => None,
        };
        let delay = match kind {
            EnemyKind::Battery => 0.12,
            EnemyKind::Carrier => 0.35,
            _ => 1.24 + (index % 3) as f32 * 0.24,
        };
        self.enemies
            .push(Enemy::new(kind, vec2(x, HUD_HEIGHT - 22.0), delay, reward));
        if stage
            .extra_wave_interval
            .is_some_and(|interval| index.is_multiple_of(interval))
        {
            let flank = if lane < 4 { 1.0 } else { -1.0 };
            for (extra, offset, lead) in [
                (EnemyKind::Debris, 115.0, 18.0),
                (EnemyKind::Drifter, 230.0, -36.0),
            ] {
                let position = vec2(
                    (x + offset * flank).clamp(35.0, WIDTH - 35.0),
                    HUD_HEIGHT - 28.0 + lead,
                );
                self.enemies.push(Enemy::new(extra, position, 0.0, None));
            }
        }
        if self.courier_wave == Some(index) {
            let position = vec2(WIDTH - x, HUD_HEIGHT - 48.0);
            self.enemies
                .push(Enemy::new(EnemyKind::LifeCourier, position, 0.0, None));
        }
        self.spawned += 1;
    }

    fn update_shots(&mut self, dt: f32) {
        let damage_per_bullet = self.profile.bullet_damage();
        self.shots.retain_mut(|bullet| {
            let damage = if bullet.missile {
                damage_per_bullet * 5 / 2
            } else {
                damage_per_bullet
            };
            let before = bullet.position;
            bullet.position += bullet.velocity * dt;
            for enemy in &mut self.enemies {
                if enemy.hp > 0 && shot_hits(before, bullet, enemy.position, enemy.radius) {
                    enemy.hp = enemy.hp.saturating_sub(damage);
                    enemy.flash = 0.13;
                    return false;
                }
            }
            if let Some(boss) = &mut self.boss
                && boss_hit(
                    boss,
                    before,
                    bullet,
                    damage,
                    &mut self.bursts,
                    &mut self.audio,
                )
            {
                return false;
            }
            bullet.in_bounds()
        });

        let target = self.player.position;
        self.enemies.retain_mut(|enemy| {
            if enemy.hp > 0 {
                return true;
            }
            if enemy.death_timer.is_none() {
                self.stats.enemies += 1;
            }
            if enemy.kind == EnemyKind::Volatile {
                let Some(timer) = &mut enemy.death_timer else {
                    enemy.death_timer = Some(0.76);
                    return true;
                };
                *timer -= dt;
                if *timer > 0.0 {
                    return true;
                }
                if enemy.position.y + 10.0 < target.y {
                    spawn_shrapnel(&mut self.hostile, enemy.position, 4, self.mode);
                }
            }
            self.audio.explosion = true;
            self.bursts
                .push(Burst::new(enemy.position, enemy.radius + 13.0, RED));
            let amount = match enemy.kind {
                EnemyKind::Battery => 36,
                EnemyKind::Carrier => 42,
                EnemyKind::Volatile => 28,
                EnemyKind::Armoured => 20,
                EnemyKind::Debris | EnemyKind::Drifter => 4,
                EnemyKind::LifeCourier => {
                    self.player.lives = self.player.lives.saturating_add(1);
                    self.message = "¡Vida extra!";
                    self.message_time = 2.1;
                    0
                }
                _ => 12,
            };
            if amount > 0 {
                self.pickups
                    .push(Pickup::new(enemy.position, Loot::Credits(amount)));
            }
            if let Some(reward) = enemy.reward {
                let position = enemy.position + vec2(21.0, 6.0);
                self.pickups.push(Pickup::new(position, reward));
            }
            false
        });

        if self.boss.as_ref().is_some_and(|boss| boss.hp == 0)
            && let Some(boss) = self.boss.take()
        {
            self.stats.bosses += 1;
            self.audio.explosion = true;
            self.bursts.push(Burst::new(boss.position, 107.0, RED));
            for offset in [-42.0, 0.0, 42.0] {
                let position = boss.position + vec2(offset, 30.0);
                self.pickups.push(Pickup::new(position, Loot::Credits(20)));
            }
            self.shots.clear();
            self.laser = None;
            self.hostile.clear();
            self.enemies.clear();
            self.phase = Phase::Salvage;
            self.salvage_left = SALVAGE_TIME;
            self.message_time = 0.0;
        }
    }

    fn update_hazards(&mut self, previous_position: Vec2, dt: f32, shield_at_start: bool) {
        let vulnerable = self.player.invulnerable == 0.0 && self.player.respawn == 0.0;
        let position = self.player.position;
        let mut hit = false;
        let mut clusters = Vec::new();
        self.hostile.retain_mut(|bullet| {
            let before = bullet.position;
            bullet.position += bullet.velocity * dt;
            // Relative motion keeps collisions reliable even while boosting.
            if vulnerable
                && before.y <= previous_position.y
                && shot_hits(
                    before + position - previous_position,
                    bullet,
                    position,
                    PLAYER_RADIUS,
                )
            {
                hit = true;
                return false;
            }
            if let Some(fuse) = &mut bullet.fuse {
                *fuse -= dt;
                if *fuse <= 0.0 {
                    if bullet.position.y + 10.0 < position.y {
                        clusters.push(bullet.position);
                    }
                    return false;
                }
            }
            bullet.in_bounds()
        });
        let cluster_wings = self.stage().cluster_wings;
        for origin in clusters {
            self.audio.explosion = true;
            self.bursts.push(Burst::new(origin, 31.0, VIOLET));
            spawn_shrapnel(&mut self.hostile, origin, cluster_wings, self.mode);
        }

        if !vulnerable {
            return;
        }
        self.enemies.retain(|enemy| {
            if enemy.hp == 0
                || enemy.position.y > position.y + PLAYER_RADIUS
                || !touching(position, PLAYER_RADIUS, enemy.position, enemy.radius)
            {
                return true;
            }
            hit = true;
            if enemy.kind == EnemyKind::Rammer {
                self.audio.explosion = true;
                self.bursts.push(Burst::new(enemy.position, 23.0, RED));
                return false;
            }
            true
        });
        let stage = self.stage();
        let boss_hit = self.boss.as_ref().is_some_and(|boss| {
            boss.touches(position, PLAYER_RADIUS)
                || boss.rival_beam(stage).is_some_and(|(origin, active)| {
                    let width = PLAYER_RADIUS + 5.0;
                    active
                        && origin.y <= previous_position.y
                        && origin.y <= position.y + PLAYER_RADIUS
                        && (previous_position.x.min(position.x) - width
                            ..=previous_position.x.max(position.x) + width)
                            .contains(&origin.x)
                })
        });
        if hit || boss_hit {
            self.take_hit(shield_at_start);
        }
    }

    fn take_hit(&mut self, shield_at_start: bool) {
        // Si el contador vence en este fotograma, el impacto no debe gastar el blindaje.
        if shield_at_start || self.player.shield_time > 0.0 {
            return;
        }
        if self.player.armour {
            self.player.armour = false;
            self.player.invulnerable = 0.85;
            self.bursts
                .push(Burst::new(self.player.position, 35.0, GOLD));
            self.message = "Blindaje consumido";
            self.message_time = 1.3;
            return;
        }

        self.player.lives -= 1;
        self.stats.lives_lost += 1;
        self.audio.explosion = true;
        self.player.weapon = 0;
        self.player.boosting = false;
        self.laser = None;
        self.laser_delay = 0.0;
        self.missile_delay = 0.0;
        self.shots.clear();
        self.bursts
            .push(Burst::new(self.player.position, 51.0, RED));
        self.player.respawn = RESPAWN_DELAY;
        self.hostile.clear();
        if self.player.lives == 0 {
            self.phase = Phase::Dying;
            self.death_left = DEATH_DRAMA_TIME;
        } else {
            self.player.position = START;
            self.player.invulnerable = RESPAWN_INVULNERABILITY;
            if self.boss.as_ref().is_some_and(Boss::rival) {
                self.rival_escort_delay = self.rival_escort_delay.min(4.5);
            }
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        self.pickups.retain_mut(|pickup| {
            pickup.age += dt;
            pickup.position.y += 53.0 * dt;
            if self.player.respawn == 0.0 {
                let distance = self.player.position.distance(pickup.position);
                let is_coin = matches!(pickup.loot, Loot::Credits(_));
                let pickup_radius = if is_coin {
                    COIN_PICKUP_RADIUS
                } else {
                    UPGRADE_PICKUP_RADIUS
                };
                if distance < pickup_radius {
                    let amount = match pickup.loot {
                        Loot::Credits(amount) => amount,
                        Loot::Weapon if self.player.weapon >= self.profile.weapon_cap() => {
                            self.message = if self.player.weapon == MAX_WEAPON {
                                "Arma al máximo: +12 monedas"
                            } else {
                                "Hace falta una licencia nueva: +12 monedas"
                            };
                            self.message_time = 1.7;
                            12
                        }
                        Loot::Weapon => {
                            self.player.weapon += 1;
                            self.message = WEAPON_NAMES[usize::from(self.player.weapon - 1)];
                            self.message_time = 1.7;
                            0
                        }
                        Loot::Shield => {
                            self.player.shield_time = SHIELD_TIME;
                            self.message = "Escudo temporal: 5 s";
                            self.message_time = 1.7;
                            0
                        }
                        Loot::Fuel => {
                            self.player.add_fuel(1.6, &self.profile);
                            self.message = "Combustible recogido";
                            self.message_time = 1.7;
                            0
                        }
                    };
                    self.profile.credits = self.profile.credits.saturating_add(amount);
                    self.stats.coins = self.stats.coins.saturating_add(amount);
                    return false;
                }
                if is_coin && distance < self.profile.coin_radius() {
                    let direction = (self.player.position - pickup.position) / distance;
                    pickup.position += direction * (160.0 * dt);
                }
            }
            pickup.position.y < HEIGHT + 18.0
        });
    }

    fn update_bursts(&mut self, dt: f32) {
        self.bursts.retain_mut(|burst| {
            burst.elapsed += dt;
            burst.elapsed < 0.65
        });
    }
}

impl Pickup {
    fn new(position: Vec2, loot: Loot) -> Self {
        Self {
            position,
            loot,
            age: 0.0,
        }
    }
}

impl Burst {
    fn new(position: Vec2, size: f32, color: Color) -> Self {
        Self {
            position,
            elapsed: 0.0,
            size,
            color,
        }
    }

    pub fn spark(&self, index: usize) -> Vec2 {
        let angle = index as f32 * TAU / 12.0;
        let length = self.size * (0.25 + self.elapsed * 2.0) * (0.66 + (index % 3) as f32 * 0.17);
        self.position + vec2(angle.cos(), angle.sin()) * length
    }
}

fn clicked(input: Input, button: Rect) -> bool {
    input
        .click
        .is_some_and(|position| button.contains(position))
}

fn boss_hit(
    boss: &mut Boss,
    before: Vec2,
    bullet: &Bullet,
    damage: u16,
    bursts: &mut Vec<Burst>,
    audio: &mut FrameAudio,
) -> bool {
    match boss.hit(before, bullet, damage) {
        Hit::Miss => false,
        Hit::BlockedOrDamaged => true,
        Hit::PartDestroyed(position) => {
            bursts.push(Burst::new(position, 54.0, RED));
            audio.explosion = true;
            true
        }
    }
}

fn spawn_shrapnel(bullets: &mut Vec<Bullet>, origin: Vec2, wings: i32, mode: Mode) {
    let first_shot = bullets.len();
    for index in -wings..=wings {
        bullets.push(falling_bullet(origin, index as f32 * 0.27, 214.0, 5.0));
    }
    if mode == Mode::Expert {
        add_second_salvo(bullets, first_shot);
    }
}

fn add_second_salvo(bullets: &mut Vec<Bullet>, first_shot: usize) {
    for index in first_shot..bullets.len() {
        let shot = bullets[index];
        // Los misiles y racimos duplican sus fragmentos, no el propio proyectil.
        if shot.fuse.is_none() {
            bullets.push(Bullet {
                velocity: shot.velocity * 0.78,
                ..shot
            });
        }
    }
}

pub(crate) fn falling_bullet(position: Vec2, angle: f32, speed: f32, radius: f32) -> Bullet {
    Bullet::new(position, vec2(angle.sin(), angle.cos()) * speed, radius)
}

pub(crate) fn laser_contact_y(origin: Vec2, center: Vec2, radius: f32) -> Option<f32> {
    let offset_x = origin.x - center.x;
    let height_squared = (radius + LASER_RADIUS).powi(2) - offset_x.powi(2);
    if height_squared < 0.0 {
        return None;
    }
    let height = height_squared.sqrt();
    let lower_edge = center.y + height;
    let upper_edge = center.y - height;
    (lower_edge >= HUD_HEIGHT && upper_edge <= origin.y).then_some(lower_edge.min(origin.y))
}

pub(crate) fn touching(a: Vec2, radius_a: f32, b: Vec2, radius_b: f32) -> bool {
    a.distance_squared(b) <= (radius_a + radius_b).powi(2)
}

pub(crate) fn shot_hits(before: Vec2, bullet: &Bullet, center: Vec2, radius: f32) -> bool {
    let path = bullet.position - before;
    let length_squared = path.length_squared();
    let fraction = if length_squared > 0.0 {
        ((center - before).dot(path) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    touching(before + path * fraction, bullet.radius, center, radius)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::Attack;

    fn collect(game: &mut Game, loot: Loot) {
        game.pickups.push(Pickup::new(game.player.position, loot));
        game.update_pickups(0.0);
    }

    fn hit(game: &mut Game) {
        let p = game.player.position;
        game.hostile.push(Bullet::new(p, Vec2::ZERO, 5.0));
        game.update_hazards(p, 0.0, false);
    }

    #[test]
    fn shield_lasts_five_seconds_and_blindage_absorbs_only_one_hit() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        game.player.armour = true;
        game.profile.cadence = 5;
        collect(&mut game, Loot::Weapon);
        collect(&mut game, Loot::Shield);
        hit(&mut game);
        game.move_player(Input::default(), 4.75);
        hit(&mut game);
        assert!(game.player.armour);
        assert_eq!(game.player.shield_time, 0.25);
        assert_eq!(game.player.lives, 3);

        game.move_player(Input::default(), 0.25);
        hit(&mut game);
        assert!(!game.player.armour);
        assert_eq!(game.player.weapon, 1);
        assert_eq!(game.player.lives, 3);

        for remaining in (0..3).rev() {
            game.move_player(Input::default(), RESPAWN_DELAY + RESPAWN_INVULNERABILITY);
            hit(&mut game);
            assert_eq!(game.player.lives, remaining);
            assert_eq!(game.player.weapon, 0);
            assert!(game.profile.cadence > 0);
        }
        assert!(game.phase == Phase::Dying);
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };
        game.update(confirm, DEATH_DRAMA_TIME / 2.0);
        assert!(game.phase == Phase::Dying);
        game.update(confirm, DEATH_DRAMA_TIME / 2.0);
        assert!(game.phase == Phase::Defeat);
        assert_eq!(game.stats.lives_lost, 3);
    }

    #[test]
    fn enemy_hit_creates_loot_that_must_be_collected() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        game.spawn_enemy();
        let position = vec2(270.0, 340.0);
        let enemy = &mut game.enemies[0];
        enemy.position = position;
        enemy.hp = 2 * game.profile.bullet_damage();
        game.shots.push(Bullet::new(
            position + vec2(0.0, 34.0),
            vec2(0.0, -610.0),
            4.0,
        ));
        game.update_shots(0.1);
        assert!(game.enemies[0].flash > 0.0);
        game.shots.push(Bullet::new(position, Vec2::ZERO, 4.0));
        game.update_shots(0.0);
        assert!(game.enemies.is_empty());
        assert_eq!(game.profile.credits, 0);
        assert_eq!(game.pickups.len(), 2);

        game.player.position = position;
        game.update_pickups(0.0);
        assert_eq!(game.profile.credits, 12);
        game.player.position = game.pickups[0].position;
        game.update_pickups(0.0);
        assert_eq!(game.player.weapon, 1);
    }

    #[test]
    fn more_enemies_drop_coins_only() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        for _ in 0..28 {
            game.spawn_enemy();
        }
        assert_eq!(
            game.enemies
                .iter()
                .filter(|enemy| enemy.reward.is_some())
                .count(),
            6
        );
        assert_eq!(
            game.enemies
                .iter()
                .filter(|enemy| matches!(enemy.reward, Some(Loot::Weapon)))
                .count(),
            3
        );
    }

    #[test]
    fn four_licenses_raise_the_cap_but_levels_still_require_drops() {
        let mut game = Game::new(Profile::default());
        game.profile.credits = 5_000;
        for _ in 0..2 {
            collect(&mut game, Loot::Weapon);
        }
        assert_eq!(game.player.weapon, 2);
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };
        game.open_shop(2);
        game.selected = ShopUpgrade::ITEMS
            .iter()
            .position(|item| matches!(item, ShopUpgrade::WeaponLicense))
            .unwrap();
        for (index, price) in [480, 760, 1150, 1650].into_iter().enumerate() {
            let at_cap = game.player.weapon;
            collect(&mut game, Loot::Weapon);
            assert_eq!(game.player.weapon, at_cap);
            let credits = game.profile.credits;
            game.update(confirm, 0.0);
            assert_eq!(game.profile.credits, credits - price);
            assert_eq!(game.profile.weapon_licenses, index as u8 + 1);
            assert_eq!(game.player.weapon, at_cap);
            collect(&mut game, Loot::Weapon);
            assert_eq!(game.player.weapon, at_cap + 1);
        }
        assert_eq!(game.player.weapon, MAX_WEAPON);
        let credits = game.profile.credits;
        game.update(confirm, 0.0);
        assert_eq!(game.profile.credits, credits);
        game.phase = Phase::Defeat;
        game.update(confirm, 0.0);
        assert_eq!(game.profile.weapon_cap(), MAX_WEAPON);
        assert_eq!(game.player.weapon, 0);
    }

    #[test]
    fn higher_weapon_levels_widen_the_fan_and_upgrade_to_four_barrels() {
        let mut game = Game::new(Profile::default());
        game.fire();
        let base_delay = game.player.shot_delay;
        assert_eq!(game.shots.len(), 1);
        game.profile.cadence = 5;
        game.profile.weapon_licenses = 4;
        let mut spreads = [0.0_f32; 2];
        for level in 1..=MAX_WEAPON {
            collect(&mut game, Loot::Weapon);
            game.shots.clear();
            game.fire();
            let straight = game
                .shots
                .iter()
                .filter(|shot| shot.velocity.x == 0.0)
                .count();
            assert_eq!(straight, if level == MAX_WEAPON { 4 } else { 2 });
            assert_eq!(game.shots.len() - straight, if level >= 2 { 2 } else { 0 });
            if level == 2 || level == 4 {
                spreads[usize::from(level / 2 - 1)] = game
                    .shots
                    .iter()
                    .map(|shot| (shot.velocity.x / shot.velocity.y).abs())
                    .fold(0.0, f32::max);
            }
        }
        assert!(spreads[0] < 220.0 / 570.0 && spreads[1] > spreads[0]);
        assert!(game.player.shot_delay < base_delay);
    }

    #[test]
    fn continuous_laser_stops_at_the_first_enemy_and_keeps_its_damage_interval() {
        let mut game = Game::new(Profile::default());
        game.profile.weapon_licenses = 1;
        for _ in 0..3 {
            collect(&mut game, Loot::Weapon);
        }
        for y in [250.0, 400.0] {
            game.spawn_enemy();
            let enemy = game.enemies.last_mut().unwrap();
            enemy.position = vec2(START.x, y);
            enemy.hp = 100;
        }
        game.update_attack(true, 0.0);
        let damage = game.profile.bullet_damage() / 3;
        assert_eq!(game.enemies[0].hp, 100);
        assert_eq!(game.enemies[1].hp, 100 - damage);
        let contact = game.laser.unwrap().end_y;
        assert!(contact > game.enemies[1].position.y);

        game.player.position.x += 3.0;
        game.update_attack(true, 0.05);
        assert_eq!(game.laser.unwrap().origin.x, game.player.position.x);
        assert!(game.laser.unwrap().end_y < contact);
        assert_eq!(game.enemies[1].hp, 100 - damage);

        game.update_attack(false, 0.01);
        assert!(game.laser.is_none());
        game.update_attack(true, 0.01);
        assert!(game.laser.is_some());
        assert!(
            game.enemies[1].hp == 100 - damage,
            "tapping must not bypass the damage interval"
        );
        game.update_attack(true, LASER_INTERVAL);
        assert_eq!(game.enemies[1].hp, 100 - 2 * damage);
        game.enemies[1].hp = 0;
        game.update_attack(true, LASER_INTERVAL);
        assert_eq!(game.enemies[0].hp, 100 - damage);
        assert!(game.laser.unwrap().end_y < 300.0);
    }

    #[test]
    fn a_boss_can_block_the_laser_without_damaging_an_enemy_behind_it() {
        let mut game = Game::new(Profile::default());
        game.start_level(6);
        game.player.weapon = 3;
        game.boss = Some(Boss::new(game.stage()));
        let boss = game.boss.as_ref().unwrap();
        let health = boss.hp;
        game.enemies.push(Enemy::new(
            EnemyKind::Scout,
            boss.position - Vec2::Y * 84.0,
            0.0,
            None,
        ));
        let enemy_health = game.enemies[0].hp;
        game.update_attack(true, 0.0);
        assert!(game.laser.unwrap().end_y > game.boss.as_ref().unwrap().position.y);
        assert_eq!(
            game.boss.as_ref().unwrap().hp,
            health,
            "closed armour blocks damage"
        );
        assert_eq!(game.enemies[0].hp, enemy_health);
    }

    #[test]
    fn rival_escorts_can_rearm_the_player_after_losing_a_life() {
        let mut game = Game::new(Profile::default());
        for level in [9, 10] {
            game.start_level(level);
            game.spawned = game.stage().wave_size;
            game.boss = Some(Boss::new(game.stage()));
            game.update_wave(6.0);
            assert_eq!(game.enemies.len(), if level == 10 { 2 } else { 0 });
        }

        assert_eq!(game.rival_escort_delay, RIVAL_ESCORT_INTERVAL);
        game.enemies.clear();
        game.player.weapon = 2;
        game.take_hit(false);
        assert_eq!(game.player.weapon, 0);
        game.update_wave(4.5);
        assert_eq!(game.enemies.len(), 2);
        for enemy in &mut game.enemies {
            assert_eq!(enemy.hp, Profile::default().bullet_damage());
            enemy.position.y = START.y - 100.0;
            game.shots
                .push(Bullet::new(enemy.position, Vec2::ZERO, 4.0));
        }
        game.update_shots(0.0);
        assert!(game.enemies.is_empty());
        assert!(
            game.pickups
                .iter()
                .any(|pickup| matches!(pickup.loot, Loot::Shield))
        );
        let weapon = game
            .pickups
            .iter()
            .find(|pickup| matches!(pickup.loot, Loot::Weapon))
            .unwrap();
        game.player.position = weapon.position;
        game.player.respawn = 0.0;
        game.update_pickups(0.0);
        assert_eq!(game.player.weapon, 1);
    }

    #[test]
    fn missile_pairs_use_a_separate_slower_cadence() {
        let mut game = Game::new(Profile::default());
        game.player.weapon = 5;
        game.update_attack(true, 0.0);
        assert_eq!(game.shots.iter().filter(|shot| shot.missile).count(), 2);
        let bullet_interval = game.profile.shot_interval();
        game.move_player(Input::default(), bullet_interval);
        game.update_attack(true, bullet_interval);
        assert_eq!(game.shots.iter().filter(|shot| shot.missile).count(), 2);
        assert_eq!(game.shots.iter().filter(|shot| !shot.missile).count(), 8);
        game.update_attack(true, MISSILE_INTERVAL);
        assert_eq!(game.shots.iter().filter(|shot| shot.missile).count(), 4);
    }

    #[test]
    fn fuel_only_drains_during_boost_and_a_shop_can_refuel_once() {
        let mut game = Game::new(Profile::default());
        let base_travel = game.player.travel(Vec2::X, false, 0.5, &game.profile).x;
        game.profile.speed = 1;
        assert!(game.player.travel(Vec2::X, false, 0.5, &game.profile).x > base_travel);
        collect(&mut game, Loot::Fuel);
        assert_eq!(game.player.fuel, 1.6);
        game.player.travel(Vec2::ZERO, true, 1.0, &game.profile);
        assert_eq!(game.player.fuel, 1.6);
        let normal = game.player.travel(Vec2::X, false, 1.0, &game.profile).x;
        assert!(game.player.travel(Vec2::X, true, 1.0, &game.profile).x > normal);
        assert!(game.player.boosting);
        game.player.travel(Vec2::X, true, 2.0, &game.profile);
        assert_eq!(game.player.fuel, 0.0);
        assert_eq!(
            game.player.travel(Vec2::X, true, 1.0, &game.profile).x,
            normal
        );
        assert!(!game.player.boosting);

        game.profile.credits = 100;
        game.profile.tank = 4;
        game.open_shop(2);
        game.selected = ShopUpgrade::ITEMS
            .iter()
            .position(|item| matches!(item, ShopUpgrade::Refuel))
            .unwrap();
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };
        game.update(confirm, 0.0);
        game.update(confirm, 0.0);
        let half = game.profile.max_fuel() / 2.0;
        assert_eq!(game.player.fuel, half);
        assert_eq!(game.profile.credits, 70);
        game.selected = ShopUpgrade::ITEMS.len();
        game.update(confirm, 0.0);
        assert_eq!(game.player.fuel, half);
        game.open_shop(3);
        game.selected = ShopUpgrade::ITEMS
            .iter()
            .position(|item| matches!(item, ShopUpgrade::Refuel))
            .unwrap();
        game.update(confirm, 0.0);
        assert_eq!(game.player.fuel, game.profile.max_fuel());
        assert_eq!(game.profile.credits, 40);
    }

    #[test]
    fn holding_fire_slows_flight_between_shots_and_releasing_restores_speed() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        let input = Input {
            movement: Vec2::X,
            ..Default::default()
        };
        let dt = 0.1;
        game.update(input, dt);
        let cruise = game.player.position.x - START.x;

        let start = game.player.position.x;
        let firing = Input {
            fire: true,
            ..input
        };
        game.update(firing, dt);
        assert_eq!(game.shots.len(), 1);
        assert!((game.player.position.x - start - cruise * FIRING_SPEED_FACTOR).abs() < 0.001);
        let start = game.player.position.x;
        game.update(firing, dt);
        assert_eq!(game.shots.len(), 1);
        assert!((game.player.position.x - start - cruise * FIRING_SPEED_FACTOR).abs() < 0.001);

        game.player.position = START;
        game.player.fuel = 1.0;
        game.update(
            Input {
                boost: true,
                ..firing
            },
            dt,
        );
        let firing_with_boost = game.player.position.x - START.x;
        assert!(firing_with_boost > cruise);
        game.player.position = START;
        game.update(
            Input {
                boost: true,
                ..input
            },
            dt,
        );
        assert!(
            (firing_with_boost - (game.player.position.x - START.x) * FIRING_SPEED_FACTOR).abs()
                < 0.001
        );
        assert!((game.player.fuel - 0.8).abs() < 0.001);
    }

    #[test]
    fn permanent_ranks_stop_at_twenty_and_survive_a_new_attempt() {
        let mut game = Game::new(Profile::default());
        game.open_shop(1);
        game.profile.credits = 100_000;
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };
        for index in 0..=4 {
            game.selected = index;
            for _ in 0..crate::profile::MAX_RANK {
                game.update(confirm, 0.0);
            }
            let balance = game.profile.credits;
            game.update(confirm, 0.0);
            assert_eq!(game.profile.credits, balance);
        }
        let profile = game.profile;
        assert_eq!(
            [
                profile.cadence,
                profile.damage,
                profile.speed,
                profile.tank,
                profile.magnet
            ],
            [crate::profile::MAX_RANK; 5]
        );
        assert!(profile.bullet_damage() > Profile::default().bullet_damage());
        game.player.armour = true;
        game.player.fuel = 1.0;
        game.player.weapon = 3;
        game.phase = Phase::Defeat;
        game.update(confirm, 0.0);
        assert_eq!(game.profile, profile);
        assert!(game.phase == Phase::Shop && game.shop_next_level == 1);
        assert!(!game.player.armour);
        assert_eq!(game.player.weapon, 0);
        assert_eq!(game.player.fuel, 1.0);
    }

    #[test]
    fn smaller_player_core_ignores_a_near_miss_but_a_center_hit_still_counts() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        game.hostile
            .push(Bullet::new(START + vec2(12.0, -0.5), Vec2::ZERO, 3.0));
        game.update_hazards(START, 0.0, false);
        assert_eq!(game.player.lives, 3);
        hit(&mut game);
        assert_eq!(game.player.lives, 2);
    }

    #[test]
    fn respawn_preserves_fuel_and_grants_three_seconds_of_visible_flight_protection() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        game.player.fuel = 1.25;
        hit(&mut game);
        assert_eq!(game.player.lives, 2);
        let boost = Input {
            movement: Vec2::X,
            boost: true,
            ..Default::default()
        };
        game.move_player(boost, RESPAWN_DELAY);
        assert_eq!(game.player.position, START);
        assert_eq!(game.player.fuel, 1.25);
        assert_eq!(game.player.respawn, 0.0);
        assert_eq!(game.player.invulnerable, 3.0);

        game.move_player(Input::default(), 2.75);
        hit(&mut game);
        assert_eq!(game.player.lives, 2);
        game.move_player(Input::default(), 0.25);
        hit(&mut game);
        assert_eq!(game.player.lives, 1);
        assert_eq!(game.player.fuel, 1.25);
    }

    #[test]
    fn upgrades_collect_from_thirty_pixels_without_expanding_coin_pickups() {
        let mut game = Game::new(Profile::default());
        for loot in [Loot::Weapon, Loot::Shield, Loot::Fuel] {
            game.pickups.push(Pickup::new(START + Vec2::X * 29.0, loot));
            game.pickups.push(Pickup::new(START + Vec2::X * 31.0, loot));
        }
        game.pickups
            .push(Pickup::new(START + Vec2::X * 29.0, Loot::Credits(12)));
        game.update_pickups(0.0);
        assert_eq!(game.player.weapon, 1);
        assert_eq!(game.player.shield_time, SHIELD_TIME);
        assert_eq!(game.player.fuel, 1.6);
        assert_eq!(game.profile.credits, 0);
        assert_eq!(game.pickups.len(), 4);
    }

    #[test]
    fn scout_and_armoured_bursts_add_salvos_without_firing_from_behind() {
        for (kind, per_salvo, delay) in
            [(EnemyKind::Scout, 2, 0.19), (EnemyKind::Armoured, 3, 0.18)]
        {
            let mut bullets = Vec::new();
            let mut enemy = Enemy::new(kind, vec2(190.0, 235.0), 0.0, None);
            enemy.advance(3, START, 0.0, &mut bullets);
            assert_eq!(bullets.len(), per_salvo);
            enemy.advance(3, START, delay / 2.0, &mut bullets);
            assert_eq!(bullets.len(), per_salvo);
            enemy.advance(3, START, delay / 2.0 + 0.01, &mut bullets);
            assert_eq!(bullets.len(), per_salvo * 2);
            assert!(bullets.iter().all(|bullet| bullet.velocity.y > 0.0));
            enemy.advance(3, Vec2::ZERO, 3.0, &mut bullets);
            assert_eq!(bullets.len(), per_salvo * 2);
        }
    }

    #[test]
    fn restoring_requires_confirmation_and_a_successful_save() {
        let profile = Profile {
            credits: 500,
            cadence: 10,
            magnet: 4,
            weapon_licenses: 2,
            ..Default::default()
        };
        let mut game = Game::new(profile);
        let reset_click = Input {
            click: Some(vec2(
                TITLE_RESTORE_BUTTON.x + 1.0,
                TITLE_RESTORE_BUTTON.y + 1.0,
            )),
            ..Default::default()
        };
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };
        game.update(reset_click, 0.0);
        assert!(game.phase == Phase::Restore);
        assert!(!game.restore_requested);
        game.update(confirm, 0.0);
        assert!(game.phase == Phase::Title);
        assert_eq!(game.profile, profile);

        game.update(
            Input {
                restore: true,
                ..Default::default()
            },
            0.0,
        );
        game.update(
            Input {
                navigate: 1,
                confirm: true,
                ..Default::default()
            },
            0.0,
        );
        assert!(game.restore_requested);
        game.finish_restore(false);
        assert_eq!(game.profile, profile);
        assert!(game.phase == Phase::Restore);
        game.update(confirm, 0.0);
        assert!(game.restore_requested);
        game.finish_restore(true);
        assert!(game.phase == Phase::Title);
        assert_eq!(game.profile, Profile::default());
        assert_eq!(game.level, 1);
        assert!(!game.restore_requested);
    }

    #[test]
    fn hit_in_the_shields_last_frame_does_not_consume_blindage() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        game.player.armour = true;
        game.player.shield_time = 0.01;
        game.hostile.push(Bullet::new(START, Vec2::ZERO, 3.0));
        game.update(Input::default(), 0.02);
        assert_eq!(game.player.shield_time, 0.0);
        assert!(game.player.armour);
        assert_eq!(game.player.lives, 3);
        hit(&mut game);
        assert!(!game.player.armour);
        assert_eq!(game.player.lives, 3);
    }

    #[test]
    fn ten_timed_sectors_have_bosses_and_only_the_last_ends_in_victory() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        game.profile.damage = 20;
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };

        for level in 1..=STAGES.len() {
            assert_eq!(game.level, level);
            let stage = game.stage();
            game.spawned = stage.wave_size;
            game.level_time = stage.boss_after - 0.1;
            game.update_wave(2.0);
            assert!(game.boss.is_none());
            game.level_time = stage.boss_after;
            game.update_wave(BOSS_ENTRY_DELAY);
            let boss = game
                .boss
                .as_mut()
                .expect("the boss enters after the wave and minimum time");
            let fixed_position = boss.position;
            boss.hp = 1;
            game.update_wave(2.0);
            if level < 8 {
                assert_eq!(game.boss.as_ref().unwrap().position, fixed_position);
            }
            assert!(!game.hostile.is_empty());

            // Haz las transiciones de combate reales, incluso en los jefes con varias piezas.
            for _ in 0..500 {
                let Some(boss) = &mut game.boss else { break };
                let stage = &STAGES[level - 1];
                boss.advance(stage, Vec2::ZERO, 0.1, &mut game.hostile, &mut game.enemies);
                let mut target = boss.position;
                if let Some((core, _, open)) = boss.core() {
                    if !open {
                        continue;
                    }
                    target = core;
                }
                if let Some(arms) = boss.arms()
                    && let Some(index) = arms.iter().position(|&hp| hp > 0)
                {
                    target = boss.arm(index).0;
                }
                game.shots.push(Bullet::new(target, Vec2::ZERO, 4.0));
                game.update_shots(0.0);
            }
            assert!(game.hostile.is_empty());
            assert!(game.phase == Phase::Salvage);
            game.update(Input::default(), SALVAGE_TIME);

            if level < STAGES.len() {
                assert!(game.phase == Phase::Shop);
                if level == 1 {
                    game.update(confirm, 0.0);
                    assert_eq!(game.profile.cadence, 0);
                    game.profile.credits = ShopUpgrade::Cadence.price(&game.profile);
                    game.update(confirm, 0.0);
                    game.update(confirm, 0.0);
                    assert_eq!(game.profile.credits, 0);
                    assert_eq!(game.profile.cadence, 1);
                }
                game.update(
                    Input {
                        navigate: -1,
                        ..Default::default()
                    },
                    0.0,
                );
                game.update(confirm, 0.0);
                assert!(game.profile.cadence > 0);
                assert!(game.pickups.is_empty());
            } else {
                assert!(game.phase == Phase::Victory);
                assert_eq!(game.stats.bosses, 10);
            }
        }
    }

    #[test]
    fn credits_keep_the_attempt_stats_until_returning_to_the_title() {
        let mut game = Game::new(Profile {
            credits: 500,
            ..Profile::default()
        });
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };
        game.open_shop(1);
        game.update(confirm, 1.0);
        assert_eq!(game.stats.upgrades, 1);
        game.start_level(STAGES.len());
        collect(&mut game, Loot::Credits(12));
        assert_eq!(game.stats.coins, 12);
        game.enemies.push(Enemy::new(
            EnemyKind::Volatile,
            vec2(100.0, 100.0),
            0.0,
            None,
        ));
        game.enemies[0].hp = 0;
        for _ in 0..3 {
            game.update_shots(0.5);
        }
        assert_eq!(game.stats.enemies, 1);
        game.phase = Phase::Salvage;
        game.salvage_left = SALVAGE_TIME;
        game.update(Input::default(), SALVAGE_TIME);
        assert!(game.phase == Phase::Victory);
        assert_eq!(game.stats.elapsed, 1.0 + f64::from(SALVAGE_TIME));

        game.update(confirm, 0.1);
        assert!(game.phase == Phase::Victory);
        assert_eq!(game.stats.elapsed, 1.0 + f64::from(SALVAGE_TIME));
        let profile = game.profile;
        game.update(confirm, CREDITS_MIN_TIME);
        assert!(game.phase == Phase::Title);
        assert_eq!(game.stats.coins, 0);
        assert_eq!(game.profile, profile);
    }

    #[test]
    fn normal_spawning_reaches_every_boss_without_skipping_waves() {
        let mut game = Game::new(Profile::default());
        let dt = 1.0 / 60.0;
        for level in 1..=STAGES.len() {
            game.start_level(level);
            game.player.invulnerable = 180.0;
            let stage = game.stage();
            while game.boss.is_none() && game.level_time < stage.boss_after + 12.0 {
                game.update(Input::default(), dt);
            }
            assert!(game.boss.is_some(), "no boss in sector {level}");
            assert!(game.enemies.is_empty());
            assert_eq!(game.spawned, stage.wave_size);
            assert!(game.level_time >= stage.boss_after + BOSS_ENTRY_DELAY);
        }
    }

    #[test]
    fn side_and_cluster_patterns_keep_attacks_in_front() {
        let mut game = Game::new(Profile::default());
        game.start_level(5);
        let stage = game.stage();
        let mut boss = Boss::new(stage);
        let origin = boss.position + vec2(0.0, 40.0);
        boss.volley = 1;
        boss.fire(stage, origin, START, &mut game.hostile);
        assert!(game.hostile.iter().any(|shot| shot.position.x < 30.0));
        assert!(
            game.hostile
                .iter()
                .any(|shot| shot.position.x > WIDTH - 30.0)
        );
        assert!(
            game.hostile
                .iter()
                .all(|shot| shot.position.x < 178.0 || shot.position.x > WIDTH - 178.0)
        );
        game.hostile.clear();

        boss.volley = 2;
        boss.fire(stage, origin, START, &mut game.hostile);
        assert_eq!(game.hostile.len(), 2);
        assert!(game.hostile.iter().all(|shot| shot.fuse.is_some()));
        game.update_hazards(START, 1.0, false);
        assert_eq!(game.hostile.len(), 18);
        assert!(
            game.hostile.iter().all(|shot| shot.velocity.y > 0.0
                && shot.position.y < START.y
                && shot.fuse.is_none())
        );

        game.hostile.clear();
        let mut behind = falling_bullet(START + vec2(0.0, 3.0), 0.0, 180.0, 5.0);
        behind.fuse = Some(0.0);
        game.hostile.push(behind);
        game.update_hazards(START, 0.0, false);
        assert!(game.hostile.is_empty());
        assert_eq!(game.player.lives, 3);

        game.player.position = vec2(WIDTH / 2.0, HUD_HEIGHT + 22.0);
        game.boss = Some(boss);
        game.update_wave(2.0);
        assert!(game.hostile.is_empty());
    }

    #[test]
    fn rammers_enter_from_sector_three_and_ram_instead_of_shooting() {
        let mut game = Game::new(Profile::default());
        for level in 1..=3 {
            game.start_level(level);
            game.spawn_enemy();
            game.spawn_enemy();
            assert_eq!(
                game.enemies
                    .iter()
                    .any(|enemy| enemy.kind == EnemyKind::Rammer),
                level == 3
            );
        }
        game.enemies.retain(|enemy| enemy.kind == EnemyKind::Rammer);
        let rammer = &mut game.enemies[0];
        rammer.position = START + vec2(55.0, -80.0);
        rammer.advance(3, START, 0.2, &mut game.hostile);
        assert!(rammer.position.x < START.x + 55.0);
        assert!(game.hostile.is_empty());
        rammer.position = START - vec2(0.0, 5.0);
        game.update_hazards(START, 0.0, false);
        assert!(game.enemies.is_empty());
        assert_eq!(game.player.lives, 2);
    }

    #[test]
    fn some_scouts_in_sector_one_die_to_a_stock_bullet() {
        let mut game = Game::new(Profile::default());
        game.start_level(1);
        game.spawn_enemy();
        game.spawn_enemy();
        assert!(game.enemies[0].kind == EnemyKind::Scout);
        let fragile = &game.enemies[1];
        assert!(fragile.kind == EnemyKind::Fragile);
        game.shots
            .push(Bullet::new(fragile.position, Vec2::ZERO, 4.0));
        game.update_shots(0.0);
        assert_eq!(game.enemies.len(), 1);
    }

    #[test]
    fn early_sectors_favour_one_shot_ships_over_armoured_ships() {
        let mut game = Game::new(Profile::default());
        for (level, counts) in [(1, (16, 4)), (2, (12, 6)), (3, (0, 10))] {
            game.start_level(level);
            for _ in 0..24 {
                game.spawn_enemy();
            }
            let count = |kind| {
                game.enemies
                    .iter()
                    .filter(|enemy| enemy.kind == kind)
                    .count()
            };
            assert_eq!(
                (count(EnemyKind::Fragile), count(EnemyKind::Armoured)),
                counts
            );
        }
    }

    #[test]
    fn free_workshop_can_equip_any_weapon_without_changing_the_campaign() {
        let profile = Profile {
            credits: 260,
            damage: 4,
            ..Profile::default()
        };
        let mut game = Game::new(profile);
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };
        game.update(
            Input {
                navigate: 1,
                ..confirm
            },
            0.0,
        );
        assert!(game.phase == Phase::SectorSelect && game.mode == Mode::Free);
        game.update(
            Input {
                click: Some(sector_button(9).center()),
                ..Default::default()
            },
            0.0,
        );
        assert!(game.phase == Phase::Shop && game.shop_next_level == 10);
        for (index, upgrade) in ShopUpgrade::ITEMS.into_iter().enumerate() {
            game.selected = index;
            game.update(confirm, 0.0);
            if upgrade.rank(&game.profile).is_some() {
                assert_eq!(upgrade.rank(&game.profile), Some(1));
            }
        }
        assert_eq!(game.profile.credits, 0);
        assert!(game.player.armour && game.player.fuel > 0.0);
        game.selected = ShopUpgrade::ITEMS
            .iter()
            .position(|upgrade| matches!(upgrade, ShopUpgrade::WeaponLicense))
            .unwrap();
        for _ in game.player.weapon..MAX_WEAPON {
            game.update(confirm, 0.0);
        }
        game.selected = ShopUpgrade::ITEMS.len();
        game.update(confirm, 0.0);
        assert_eq!((game.level, game.player.weapon), (10, MAX_WEAPON));
        game.profile.credits += 100;
        assert_eq!(game.profile_to_save(), profile);

        game.update(
            Input {
                menu: true,
                ..Default::default()
            },
            0.0,
        );
        game.update(
            Input {
                navigate: 1,
                ..confirm
            },
            0.0,
        );
        assert!(game.phase == Phase::Title);
        assert_eq!(game.profile, profile);
    }

    #[test]
    fn expert_doubles_enemy_and_boss_shots_without_duplicating_missile_carriers() {
        let mut game = Game::new(Profile::default());
        game.update(
            Input {
                navigate: -1,
                confirm: true,
                ..Default::default()
            },
            0.0,
        );
        assert!(game.mode == Mode::Expert && game.phase == Phase::Playing);
        for (mode, multiplier) in [(Mode::Normal, 1), (Mode::Expert, 2)] {
            game.mode = mode;
            game.start_level(2);
            game.spawn_delay = 100.0;
            game.enemies.push(Enemy::new(
                EnemyKind::Armoured,
                vec2(270.0, 200.0),
                0.0,
                None,
            ));
            game.update_wave(0.0);
            assert_eq!(game.hostile.len(), 3 * multiplier);
            game.enemies.clear();
            game.hostile.clear();

            game.start_level(10);
            game.spawn_delay = 100.0;
            let mut boss = Boss::new(game.stage());
            boss.shot_delay = 0.0;
            game.boss = Some(boss);
            game.update_wave(0.0);
            assert_eq!(game.hostile.len(), 6 * multiplier);
            game.hostile.clear();
            game.boss.as_mut().unwrap().shot_delay = 0.0;
            game.update_wave(0.0);
            assert_eq!(game.hostile.len(), 2);
            game.update_hazards(START, 1.0, false);
            assert_eq!(game.hostile.len(), 18 * multiplier);
        }
    }

    #[test]
    fn max_magnet_attracts_far_coins_but_not_powerups() {
        let mut game = Game::new(Profile::default());
        let loot_position = START - vec2(125.0, 0.0);
        for loot in [Loot::Credits(12), Loot::Weapon, Loot::Shield, Loot::Fuel] {
            game.pickups.push(Pickup::new(loot_position, loot));
        }
        game.update_pickups(0.1);
        assert!(
            game.pickups
                .iter()
                .all(|pickup| pickup.position.x == loot_position.x)
        );
        game.profile.magnet = crate::profile::MAX_RANK;
        game.update_pickups(0.1);
        assert!(game.pickups[0].position.x > loot_position.x);
        assert!(
            game.pickups[1..]
                .iter()
                .all(|pickup| pickup.position.x == loot_position.x)
        );
    }

    #[test]
    fn centinela_can_hit_stationary_players_on_both_edges() {
        for x in [20.0, 160.0, 270.0, 400.0, WIDTH - 20.0] {
            let mut game = Game::new(Profile::default());
            game.start_level(1);
            game.spawned = game.stage().wave_size;
            game.boss = Some(Boss::new(game.stage()));
            game.player.position.x = x;
            for _ in 0..360 {
                game.update(Input::default(), 1.0 / 60.0);
                if game.player.lives < 3 {
                    break;
                }
            }
            assert!(game.player.lives < 3, "safe spot at {x}");
        }
    }

    #[test]
    fn batteries_stop_and_burst_and_volatile_enemies_wait_before_exploding() {
        let mut game = Game::new(Profile::default());
        game.start_level(7);
        let battery = vec2(220.0, 225.0);
        game.enemies
            .push(Enemy::new(EnemyKind::Battery, battery, 0.0, None));
        game.enemies[0].advance(7, START, 0.05, &mut game.hostile);
        assert_eq!(game.enemies[0].position, battery);
        game.enemies[0].advance(7, START, 0.14, &mut game.hostile);
        assert_eq!(game.hostile.len(), 10);
        game.enemies.clear();
        game.hostile.clear();

        let position = vec2(220.0, 322.0);
        let mut volatile = Enemy::new(EnemyKind::Volatile, position, 0.0, None);
        volatile.hp = 0;
        game.enemies.push(volatile);
        game.update_shots(0.0);
        assert!(game.enemies[0].death_timer.is_some());
        game.enemies[0].advance(7, START, 0.5, &mut game.hostile);
        game.update_shots(0.5);
        assert_eq!(game.enemies[0].position, position);
        assert!(game.hostile.is_empty());
        game.update_shots(0.3);
        assert!(game.enemies.is_empty());
        assert_eq!(game.hostile.len(), 9);
        assert!(game.hostile.iter().all(|bullet| bullet.velocity.y > 0.0));
        assert!(game.audio.explosion);
    }

    #[test]
    fn late_bosses_block_hits_in_their_protected_phases_and_spawn_rammers() {
        let mut game = Game::new(Profile::default());
        game.start_level(6);
        let mut boss = Boss::new(game.stage());
        let core = boss.core().unwrap().0;
        let bullet = Bullet::new(core, Vec2::ZERO, 3.0);
        let original = boss.hp;
        boss.hit(core, &bullet, 100);
        assert_eq!(boss.hp, original);
        boss.advance(
            game.stage(),
            START,
            3.1,
            &mut game.hostile,
            &mut game.enemies,
        );
        boss.hit(core, &bullet, 100);
        assert_eq!(boss.hp, original - 100);

        game.start_level(7);
        let mut boss = Boss::new(game.stage());
        let head = boss.position;
        let bullet = Bullet::new(head, Vec2::ZERO, 3.0);
        let original = boss.hp;
        boss.hit(head, &bullet, 100);
        assert_eq!(boss.hp, original);
        for arm in 0..2 {
            let position = boss.arm(arm).0;
            let bullet = Bullet::new(position, Vec2::ZERO, 3.0);
            assert!(matches!(
                boss.hit(position, &bullet, u16::MAX),
                Hit::PartDestroyed(_)
            ));
        }
        boss.hit(head, &bullet, 100);
        assert_eq!(boss.hp, original - 100);

        game.start_level(8);
        let mut boss = Boss::new(game.stage());
        boss.volley = 1;
        boss.advance(
            game.stage(),
            START,
            2.0,
            &mut game.hostile,
            &mut game.enemies,
        );
        assert_eq!(game.enemies.len(), 2);
        assert!(
            game.enemies
                .iter()
                .all(|enemy| enemy.kind == EnemyKind::Rammer && enemy.position.y < START.y)
        );
        let position = boss.position;
        let bullet = Bullet::new(position, Vec2::ZERO, 3.0);
        assert!(matches!(
            boss.hit(position, &bullet, u16::MAX),
            Hit::PartDestroyed(_)
        ));
        assert!(boss.position.y < position.y);
        assert_eq!(boss.serpent(), Some((1, true)));
        let position = boss.position;
        let bullet = Bullet::new(position, Vec2::ZERO, 3.0);
        let hp = boss.hp;
        boss.hit(position, &bullet, u16::MAX);
        assert_eq!(boss.hp, hp);
    }

    #[test]
    fn debris_and_drifters_add_targets_from_sector_three_without_shooting() {
        let mut game = Game::new(Profile::default());
        for level in [2, 3] {
            game.start_level(level);
            game.spawn_enemy();
            assert_eq!(
                game.enemies
                    .iter()
                    .any(|enemy| enemy.kind == EnemyKind::Debris),
                level == 3
            );
            assert_eq!(
                game.enemies
                    .iter()
                    .any(|enemy| enemy.kind == EnemyKind::Drifter),
                level == 3
            );
        }
        let enemy = game
            .enemies
            .iter_mut()
            .find(|enemy| enemy.kind == EnemyKind::Debris)
            .unwrap();
        let start = enemy.position;
        enemy.advance(3, START, 0.5, &mut game.hostile);
        assert!(enemy.position.y > start.y && enemy.position.x != start.x);
        assert!(game.hostile.is_empty());

        let position = enemy.position;
        game.shots.push(Bullet::new(position, Vec2::ZERO, 4.0));
        game.profile.damage = 20;
        for _ in 0..3 {
            game.shots.push(Bullet::new(position, Vec2::ZERO, 4.0));
        }
        game.update_shots(0.0);
        assert!(
            !game
                .enemies
                .iter()
                .any(|enemy| enemy.kind == EnemyKind::Debris)
        );
    }

    #[test]
    fn rare_courier_appears_once_if_selected_and_grants_a_life_only_when_destroyed() {
        let mut game = Game::new(Profile::default());
        game.start_level(2);
        assert!(game.courier_wave.is_none());
        game.start_level(3);
        game.courier_wave = Some(2);
        for _ in 0..4 {
            game.spawn_enemy();
        }
        let mut couriers = game
            .enemies
            .iter_mut()
            .filter(|enemy| enemy.kind == EnemyKind::LifeCourier);
        let courier = couriers.next().unwrap();
        let before = courier.position;
        courier.advance(3, START, 0.25, &mut game.hostile);
        assert!(courier.position.y > before.y + 90.0);
        assert!(game.hostile.is_empty());
        let target = courier.position;
        assert!(couriers.next().is_none());
        assert_eq!(game.player.lives, 3);
        game.profile.damage = 20;
        game.shots.push(Bullet::new(target, Vec2::ZERO, 4.0));
        game.update_shots(0.0);
        assert_eq!(game.player.lives, 4);
        game.update_shots(0.0);
        assert_eq!(game.player.lives, 4);
    }

    #[test]
    fn carriers_launch_four_rammers_in_front_and_start_in_sector_eight() {
        let mut game = Game::new(Profile::default());
        for level in [7, 8] {
            game.start_level(level);
            game.spawned = 9;
            game.spawn_enemy();
            assert_eq!(
                game.enemies
                    .iter()
                    .any(|enemy| enemy.kind == EnemyKind::Carrier),
                level == 8
            );
        }
        let carrier = game
            .enemies
            .iter_mut()
            .find(|enemy| enemy.kind == EnemyKind::Carrier)
            .unwrap();
        carrier.position = vec2(270.0, 170.0);
        carrier.advance(8, START, 1.0, &mut game.hostile);
        assert!(carrier.position.y < 270.0);
        assert!(carrier.deploy(vec2(270.0, HUD_HEIGHT), 2.0).is_none());
        for _ in 0..4 {
            let child = carrier.deploy(START, 1.2).expect("a launched ship");
            assert!(child.kind == EnemyKind::Rammer && child.position.y < START.y);
        }
        assert!(carrier.deploy(START, 2.0).is_none());
        assert!(game.hostile.is_empty());
    }

    #[test]
    fn serpent_sways_in_every_section() {
        let mut game = Game::new(Profile::default());
        game.start_level(8);
        let mut boss = Boss::new(game.stage());
        for section in 0..4 {
            boss.advance(
                game.stage(),
                START,
                0.70,
                &mut game.hostile,
                &mut game.enemies,
            );
            assert_eq!(boss.serpent(), Some((section, false)));
            let before = boss.serpent_positions();
            boss.advance(
                game.stage(),
                START,
                0.32,
                &mut game.hostile,
                &mut game.enemies,
            );
            let after = boss.serpent_positions();
            assert_eq!(boss.position, after[section]);
            assert!(
                before
                    .into_iter()
                    .zip(after)
                    .all(|(a, b)| a.x != b.x && a.y == b.y)
            );
            let p = boss.position;
            boss.hit(p, &Bullet::new(p, Vec2::ZERO, 3.0), u16::MAX);
        }
        assert_eq!(boss.hp, 0);
    }

    #[test]
    fn colossus_gates_three_subsystems_and_confines_the_player_to_the_hull() {
        let mut game = Game::new(Profile::default());
        game.start_level(9);
        let mut boss = Boss::new(game.stage());
        for (index, attack) in [Attack::Aimed, Attack::Sides, Attack::Cluster]
            .into_iter()
            .enumerate()
        {
            assert_eq!(boss.colossus(), Some((index, true)));
            assert_eq!(boss.next_attack(game.stage()), attack);
            let position = boss.position;
            let shot = Bullet::new(position, Vec2::ZERO, 4.0);
            let hp = boss.hp;
            boss.hit(position, &shot, u16::MAX);
            assert_eq!(boss.hp, hp);
            boss.advance(
                game.stage(),
                START,
                1.3,
                &mut game.hostile,
                &mut game.enemies,
            );
            boss.hit(position, &shot, u16::MAX);
        }
        assert_eq!(boss.hp, 0);
        game.boss = Some(Boss::new(game.stage()));
        game.player.position.x = 2.0;
        game.move_player(Input::default(), 0.0);
        assert!(game.player.position.x > game.boss.as_ref().unwrap().arena_margin());
    }

    #[test]
    fn rival_is_small_and_mobile_and_telegraphs_its_beam() {
        let mut game = Game::new(Profile::default());
        game.start_level(10);
        let mut boss = Boss::new(game.stage());
        assert!(boss.radius <= PLAYER_RADIUS * 2.0);
        let start = boss.position;
        boss.advance(
            game.stage(),
            START,
            0.5,
            &mut game.hostile,
            &mut game.enemies,
        );
        assert_ne!(boss.position, start);
        boss.volley = 4;
        boss.shot_delay = 0.3;
        let (origin, active) = boss.rival_beam(game.stage()).unwrap();
        assert!(!active);
        boss.advance(
            game.stage(),
            START,
            0.31,
            &mut game.hostile,
            &mut game.enemies,
        );
        assert_eq!(boss.rival_beam(game.stage()), Some((origin, true)));
        game.player.position = vec2(origin.x, START.y);
        game.boss = Some(boss);
        game.update_hazards(game.player.position, 0.0, false);
        assert_eq!(game.player.lives, 2);

        let stage = game.stage();
        let mut boss = Boss::new(stage);
        boss.volley = 4;
        boss.shot_delay = 0.01;
        boss.advance(
            stage,
            Vec2::ZERO,
            0.02,
            &mut game.hostile,
            &mut game.enemies,
        );
        assert_eq!(boss.volley, 5);
        assert_eq!(boss.rival_beam(stage), None);
    }
}
