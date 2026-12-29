use macroquad::prelude::*;

use crate::boss::Boss;
use crate::equipment::{Player, ShopUpgrade};
use crate::input::Input;
use crate::profile::Profile;
use crate::stage::{STAGES, Stage};

mod combat;
mod enemies;
mod menus;
mod pickups;
#[cfg(test)]
mod tests;
mod waves;

pub use combat::{Bullet, Burst, Laser};
pub(crate) use combat::{enemy_can_fire, falling_bullet, laser_contact_y, shot_hits, touching};
pub use enemies::{Enemy, EnemyKind};
pub use menus::{
    PAUSE_RESUME_BUTTON, PAUSE_TITLE_BUTTON, RESTORE_ACCEPT_BUTTON, RESTORE_CANCEL_BUTTON,
    TITLE_RESTORE_BUTTON, mode_button, sector_button,
};
pub use pickups::{Loot, Pickup};

use menus::clicked;

pub const WIDTH: f32 = 540.0;
pub const HEIGHT: f32 = 760.0;
pub const HUD_HEIGHT: f32 = 66.0;
const START: Vec2 = vec2(WIDTH / 2.0, HEIGHT - 76.0);
pub const SIDE_LANE_WIDTH: f32 = 44.0;
const BOSS_ENTRY_DELAY: f32 = 1.8;
const SALVAGE_TIME: f32 = 6.0;
pub const DEATH_DRAMA_TIME: f32 = 2.4;
pub const CREDITS_MIN_TIME: f32 = 3.0;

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
                    *self = Self::new(self.profile);
                    self.mode = mode;
                    self.campaign_profile = campaign_profile;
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
}
