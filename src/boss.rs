use macroquad::prelude::*;

use crate::equipment::HP_UNIT;
use crate::game::{
    Bullet, Enemy, EnemyKind, HUD_HEIGHT, SIDE_LANE_WIDTH, WIDTH, enemy_can_fire, falling_bullet,
    laser_contact_y, shot_hits, touching,
};
use crate::stage::{Attack, BossForm, Stage};

const ARM_RADIUS: f32 = 31.0;
const ARM_HP: u16 = 48 * HP_UNIT;
const CORE_RADIUS: f32 = 24.0;
const CORE_OFFSET: Vec2 = vec2(0.0, 33.0);
const SHUTTER_CYCLE: f32 = 4.8;
const SHUTTER_OPEN_FROM: f32 = 2.9;
pub const SERPENT_SECTIONS: [Vec2; 4] = [
    vec2(270.0, 306.0),
    vec2(156.0, 252.0),
    vec2(380.0, 199.0),
    vec2(270.0, 145.0),
];
pub const COLOSSUS_PARTS: [(Vec2, &str); 3] = [
    (vec2(164.0, 237.0), "PROPULSOR"),
    (vec2(374.0, 206.0), "REFRIGERACIÓN"),
    (vec2(270.0, 161.0), "REACTOR"),
];
const COLOSSUS_MARGIN: f32 = 67.0;
const BEAM_WARNING: f32 = 0.68;

enum Rig {
    Standard,
    Shutter { time: f32 },
    Arms { hp: [u16; 2], flash: [f32; 2] },
    Serpent { section: usize, reveal: f32 },
    Colossus { section: usize, reveal: f32 },
    Rival { beam_flash: f32 },
}

pub enum Hit {
    Miss,
    BlockedOrDamaged,
    PartDestroyed(Vec2),
}

pub struct Boss {
    pub position: Vec2,
    pub radius: f32,
    pub hp: u16,
    max_hp: u16,
    pub flash: f32,
    pub shot_delay: f32,
    pub(crate) volley: usize,
    age: f32,
    rig: Rig,
}

impl Boss {
    pub(crate) fn new(stage: &Stage) -> Self {
        let hp = stage.boss_hp * HP_UNIT;
        let (position, radius, rig) = match stage.boss_form {
            BossForm::Standard => (vec2(WIDTH / 2.0, 157.0), 49.0, Rig::Standard),
            BossForm::Shutter => (vec2(WIDTH / 2.0, 176.0), 53.0, Rig::Shutter { time: 0.0 }),
            BossForm::Arms => (
                vec2(WIDTH / 2.0, 176.0),
                49.0,
                Rig::Arms {
                    hp: [ARM_HP; 2],
                    flash: [0.0; 2],
                },
            ),
            BossForm::Serpent => (
                SERPENT_SECTIONS[0],
                38.0,
                Rig::Serpent {
                    section: 0,
                    reveal: 0.0,
                },
            ),
            BossForm::Colossus => (
                COLOSSUS_PARTS[0].0,
                36.0,
                Rig::Colossus {
                    section: 0,
                    reveal: 1.25,
                },
            ),
            BossForm::Rival => (
                vec2(WIDTH / 2.0, 170.0),
                15.0,
                Rig::Rival { beam_flash: 0.0 },
            ),
        };
        Self {
            position,
            radius,
            hp,
            max_hp: hp,
            flash: 0.0,
            shot_delay: 1.65,
            volley: 0,
            age: 0.0,
            rig,
        }
    }

    pub fn core(&self) -> Option<(Vec2, f32, bool)> {
        let Rig::Shutter { time } = self.rig else {
            return None;
        };
        Some((
            self.position + CORE_OFFSET,
            CORE_RADIUS,
            time >= SHUTTER_OPEN_FROM,
        ))
    }

    pub fn arms(&self) -> Option<[u16; 2]> {
        match self.rig {
            Rig::Arms { hp, .. } => Some(hp),
            _ => None,
        }
    }

    fn arm_position(center: Vec2, arm: usize) -> Vec2 {
        center + vec2(if arm == 0 { -109.0 } else { 109.0 }, 25.0)
    }

    pub fn arm(&self, index: usize) -> (Vec2, f32, f32, bool) {
        let Rig::Arms { hp, flash } = self.rig else {
            unreachable!("only Tenaza has arms")
        };
        (
            Self::arm_position(self.position, index),
            ARM_RADIUS,
            f32::from(hp[index]) / f32::from(ARM_HP),
            flash[index] > 0.0,
        )
    }

    pub fn muzzle(&self) -> Vec2 {
        self.position + vec2(0.0, self.radius * 0.80)
    }

    pub fn serpent(&self) -> Option<(usize, bool)> {
        match self.rig {
            Rig::Serpent { section, reveal } => Some((section, reveal > 0.0)),
            _ => None,
        }
    }

    pub fn serpent_positions(&self) -> [Vec2; SERPENT_SECTIONS.len()] {
        serpent_positions(self.age)
    }

    pub fn colossus(&self) -> Option<(usize, bool)> {
        match self.rig {
            Rig::Colossus { section, reveal } => Some((section, reveal > 0.0)),
            _ => None,
        }
    }

    pub fn rival(&self) -> bool {
        matches!(self.rig, Rig::Rival { .. })
    }

    pub fn arena_margin(&self) -> f32 {
        if self.colossus().is_some() {
            COLOSSUS_MARGIN
        } else {
            0.0
        }
    }

    pub fn side_lane_width(&self) -> f32 {
        if self.colossus().is_some() {
            36.0
        } else {
            SIDE_LANE_WIDTH
        }
    }

    pub fn rival_beam(&self, stage: &Stage) -> Option<(Vec2, bool)> {
        let Rig::Rival { beam_flash } = self.rig else {
            return None;
        };
        let active = beam_flash > 0.0;
        (active || (self.next_attack(stage) == Attack::Beam && self.shot_delay <= BEAM_WARNING))
            .then(|| (self.muzzle(), active))
    }

    fn revealing_part(&self) -> bool {
        self.serpent()
            .or_else(|| self.colossus())
            .is_some_and(|(_, revealing)| revealing)
    }

    pub fn health_fraction(&self) -> f32 {
        match self.rig {
            Rig::Arms { hp, .. } => {
                f32::from(self.hp + hp.into_iter().sum::<u16>())
                    / f32::from(self.max_hp + ARM_HP * 2)
            }
            Rig::Serpent { section, .. } => self.multi_part_health(section, SERPENT_SECTIONS.len()),
            Rig::Colossus { section, .. } => self.multi_part_health(section, COLOSSUS_PARTS.len()),
            _ => f32::from(self.hp) / f32::from(self.max_hp),
        }
    }

    fn multi_part_health(&self, section: usize, total: usize) -> f32 {
        (f32::from(self.hp) / f32::from(self.max_hp) + (total - section - 1) as f32) / total as f32
    }

    pub(crate) fn advance(
        &mut self,
        stage: &Stage,
        target: Vec2,
        dt: f32,
        bullets: &mut Vec<Bullet>,
        enemies: &mut Vec<Enemy>,
    ) {
        self.flash = (self.flash - dt).max(0.0);
        self.age += dt;
        let lock_rival = self
            .rival_beam(stage)
            .is_some_and(|(origin, active)| active || enemy_can_fire(origin, target));
        match &mut self.rig {
            Rig::Shutter { time } => *time = (*time + dt) % SHUTTER_CYCLE,
            Rig::Arms { flash, .. } => {
                for timer in flash {
                    *timer = (*timer - dt).max(0.0);
                }
            }
            Rig::Serpent { section, reveal } => {
                *reveal = (*reveal - dt).max(0.0);
                self.position = serpent_positions(self.age)[*section];
            }
            Rig::Colossus { reveal, .. } => *reveal = (*reveal - dt).max(0.0),
            Rig::Rival { beam_flash } => {
                *beam_flash = (*beam_flash - dt).max(0.0);
                if !lock_rival {
                    let phase = if self.hp < self.max_hp / 2 { 1.32 } else { 1.0 };
                    let t = self.age * phase;
                    let x =
                        WIDTH / 2.0 + (t * 1.67).sin() * 167.0 + (target.x - WIDTH / 2.0) * 0.14;
                    let y = 215.0 + (t * 1.26).sin() * 58.0 + (t * 2.1).sin() * 22.0;
                    self.position += (vec2(x, y) - self.position).clamp_length_max(275.0 * dt);
                }
            }
            _ => {}
        }
        self.shot_delay -= dt;
        if self.shot_delay > 0.0 || self.revealing_part() {
            return;
        }

        let origin = self.muzzle();
        if let Some(arms) = self.arms()
            && arms != [0, 0]
        {
            for (index, hp) in arms.into_iter().enumerate() {
                let arm_origin = Self::arm_position(self.position, index) + vec2(0.0, 20.0);
                if hp > 0 && enemy_can_fire(arm_origin, target) {
                    let aim = aimed_angle(arm_origin, target);
                    for offset in [-0.32, -0.15, 0.0, 0.15, 0.32] {
                        bullets.push(falling_bullet(
                            arm_origin,
                            (aim + offset).clamp(-1.42, 1.42),
                            stage.bullet_speed,
                            7.5,
                        ));
                    }
                }
            }
            self.shot_delay = stage.boss_interval;
        } else {
            let has_target = enemy_can_fire(origin, target);
            if has_target {
                let attack = self.next_attack(stage);
                if attack == Attack::Beam
                    && let Rig::Rival { beam_flash } = &mut self.rig
                {
                    *beam_flash = 0.19;
                } else if attack == Attack::Rammers {
                    let active = enemies
                        .iter()
                        .filter(|enemy| enemy.kind == EnemyKind::Rammer)
                        .count();
                    for offset in [-55.0, 55.0]
                        .into_iter()
                        .take(4_usize.saturating_sub(active))
                    {
                        let position =
                            vec2((origin.x + offset).clamp(20.0, WIDTH - 20.0), origin.y);
                        enemies.push(Enemy::rammer_at(position));
                    }
                    bullets.push(falling_bullet(
                        origin,
                        aimed_angle(origin, target),
                        stage.bullet_speed,
                        7.0,
                    ));
                } else {
                    self.fire(stage, origin, target, bullets);
                }
            }
            if self.rival() || has_target {
                self.volley += 1;
            }
            let interval = if self.arms().is_some() {
                stage.boss_interval * 0.69
            } else if self.rival() && self.hp < self.max_hp / 2 {
                stage.boss_interval * 0.62
            } else {
                stage.boss_interval
            };
            self.shot_delay = if self.rival() && self.next_attack(stage) == Attack::Beam {
                interval.max(BEAM_WARNING)
            } else {
                interval
            };
        }
    }

    pub fn next_attack(&self, stage: &Stage) -> Attack {
        if self.arms().is_some_and(|arms| arms != [0, 0]) {
            return Attack::Fan;
        }
        if let Some((section, _)) = self.colossus() {
            let attacks_per_part = stage.attacks.len() / COLOSSUS_PARTS.len();
            return stage.attacks[section * attacks_per_part + self.volley % attacks_per_part];
        }
        stage.attacks[self.volley % stage.attacks.len()]
    }

    pub(crate) fn fire(
        &self,
        stage: &Stage,
        origin: Vec2,
        target: Vec2,
        bullets: &mut Vec<Bullet>,
    ) {
        let aim = aimed_angle(origin, target);
        match self.next_attack(stage) {
            Attack::Aimed => {
                for offset in [-0.12, 0.0, 0.12] {
                    let angle = (aim + offset).clamp(-1.54, 1.54);
                    bullets.push(falling_bullet(
                        origin,
                        angle,
                        stage.bullet_speed + 30.0,
                        7.0,
                    ));
                }
            }
            Attack::Fan => {
                let sweep = (self.volley as f32 * 0.81).sin() * 0.20;
                let center = (aim * 0.46 + sweep).clamp(-0.25, 0.25);
                for index in -stage.fan_wings..=stage.fan_wings {
                    let angle = (index as f32 * 0.18 + center).clamp(-1.48, 1.48);
                    bullets.push(falling_bullet(origin, angle, stage.bullet_speed, 7.0));
                }
            }
            Attack::Curtain => {
                let gap = self.volley * 3 % 9;
                let first = self.arena_margin() + 25.0;
                let spacing = (WIDTH - first * 2.0) / 10.0;
                for lane in 0..11 {
                    if lane != gap && lane != gap + 1 {
                        let position = vec2(first + lane as f32 * spacing, origin.y);
                        bullets.push(falling_bullet(position, 0.0, stage.bullet_speed, 7.0));
                    }
                }
            }
            Attack::Sides => {
                let lane_width = self.side_lane_width();
                for lane in 0..stage.side_lanes {
                    let center = self.arena_margin() + (lane as f32 + 0.5) * lane_width;
                    let front = origin.y - lane as f32 * 17.0;
                    for row in 0..3 {
                        for offset in [-10.0, 10.0] {
                            let y = (front - row as f32 * 17.0).max(HUD_HEIGHT);
                            let x = center + offset;
                            for side_x in [x, WIDTH - x] {
                                bullets.push(falling_bullet(
                                    vec2(side_x, y),
                                    0.0,
                                    stage.bullet_speed * 0.84,
                                    9.0,
                                ));
                            }
                        }
                    }
                }
            }
            Attack::Cluster => {
                let center = (stage.cluster_count as f32 - 1.0) / 2.0;
                for index in 0..stage.cluster_count {
                    let angle = aim.clamp(-0.38, 0.38) + (index as f32 - center) * 0.44;
                    let mut carrier = falling_bullet(origin, angle, 171.0, 11.0);
                    carrier.fuse = Some(0.9);
                    bullets.push(carrier);
                }
            }
            Attack::Quad => {
                for offset in [-17.0, -6.0, 6.0, 17.0] {
                    bullets.push(falling_bullet(
                        origin + vec2(offset, 0.0),
                        aim.clamp(-0.55, 0.55),
                        stage.bullet_speed,
                        5.5,
                    ));
                }
                for offset in [-0.39, 0.39] {
                    bullets.push(falling_bullet(
                        origin,
                        aim.clamp(-0.67, 0.67) + offset,
                        stage.bullet_speed,
                        6.0,
                    ));
                }
            }
            Attack::Missiles => {
                for side in [-1.0, 1.0] {
                    let position = origin + vec2(19.0 * side, 0.0);
                    let mut missile =
                        falling_bullet(position, aim.clamp(-0.78, 0.78) + side * 0.21, 179.0, 9.0);
                    missile.fuse = Some(0.97);
                    missile.missile = true;
                    bullets.push(missile);
                }
            }
            Attack::Rammers | Attack::Beam => {}
        }
    }

    pub(crate) fn laser_contact_y(&self, origin: Vec2) -> Option<f32> {
        if self.hp == 0 {
            return None;
        }
        let hull = laser_contact_y(origin, self.position, self.radius);
        let core = self
            .core()
            .and_then(|(center, radius, _)| laser_contact_y(origin, center, radius));
        let arms = self
            .arms()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(index, hp)| {
                if hp == 0 {
                    return None;
                }
                let (center, radius, _, _) = self.arm(index);
                laser_contact_y(origin, center, radius)
            });
        hull.into_iter()
            .chain(core)
            .chain(arms)
            .max_by(f32::total_cmp)
    }

    pub(crate) fn hit(&mut self, start: Vec2, bullet: &Bullet, damage: u16) -> Hit {
        if self.hp == 0 {
            return Hit::Miss;
        }
        let hull_hit = shot_hits(start, bullet, self.position, self.radius);
        match &mut self.rig {
            Rig::Shutter { time } => {
                if !shot_hits(start, bullet, self.position + CORE_OFFSET, CORE_RADIUS) {
                    return if hull_hit {
                        Hit::BlockedOrDamaged
                    } else {
                        Hit::Miss
                    };
                }
                if *time < SHUTTER_OPEN_FROM {
                    return Hit::BlockedOrDamaged;
                }
            }
            Rig::Arms { hp, flash } if *hp != [0, 0] => {
                for (index, health) in hp.iter_mut().enumerate() {
                    let position = Self::arm_position(self.position, index);
                    if *health != 0 && shot_hits(start, bullet, position, ARM_RADIUS) {
                        *health = health.saturating_sub(damage);
                        flash[index] = 0.12;
                        if *health == 0 {
                            if *hp == [0, 0] {
                                self.volley = 0;
                                self.shot_delay = 0.85;
                            }
                            return Hit::PartDestroyed(position);
                        }
                        return Hit::BlockedOrDamaged;
                    }
                }
                return if hull_hit {
                    Hit::BlockedOrDamaged
                } else {
                    Hit::Miss
                };
            }
            Rig::Serpent { reveal, .. } | Rig::Colossus { reveal, .. } if *reveal > 0.0 => {
                return if hull_hit {
                    Hit::BlockedOrDamaged
                } else {
                    Hit::Miss
                };
            }
            _ if !hull_hit => return Hit::Miss,
            _ => {}
        }

        self.hp = self.hp.saturating_sub(damage);
        self.flash = 0.10;
        if self.hp == 0 {
            let next_position = match &mut self.rig {
                Rig::Serpent { section, reveal } if *section + 1 < SERPENT_SECTIONS.len() => {
                    *section += 1;
                    *reveal = 0.65;
                    Some(serpent_positions(self.age)[*section])
                }
                Rig::Colossus { section, reveal } if *section + 1 < COLOSSUS_PARTS.len() => {
                    *section += 1;
                    *reveal = 1.10;
                    self.volley = 0;
                    Some(COLOSSUS_PARTS[*section].0)
                }
                _ => None,
            };
            if let Some(next) = next_position {
                let destroyed = self.position;
                self.position = next;
                self.hp = self.max_hp;
                self.shot_delay = 1.2;
                self.flash = 0.0;
                return Hit::PartDestroyed(destroyed);
            }
        }
        Hit::BlockedOrDamaged
    }

    pub(crate) fn touches(&self, position: Vec2, radius: f32) -> bool {
        if self.revealing_part() {
            return false;
        }
        touching(position, radius, self.position, self.radius)
            || self
                .core()
                .is_some_and(|(core, size, _)| touching(position, radius, core, size))
            || self.arms().is_some_and(|arms| {
                arms.into_iter().enumerate().any(|(index, hp)| {
                    hp > 0
                        && touching(
                            position,
                            radius,
                            Self::arm_position(self.position, index),
                            ARM_RADIUS,
                        )
                })
            })
    }
}

fn serpent_positions(age: f32) -> [Vec2; SERPENT_SECTIONS.len()] {
    std::array::from_fn(|index| {
        SERPENT_SECTIONS[index] + vec2((age * 1.82 - index as f32 * 0.78).sin() * 82.0, 0.0)
    })
}

fn aimed_angle(origin: Vec2, target: Vec2) -> f32 {
    (target.x - origin.x).atan2(target.y - origin.y)
}
