use macroquad::prelude::*;

use crate::equipment::HP_UNIT;
use crate::profile::Profile;

use super::{Bullet, HUD_HEIGHT, Loot, WIDTH, enemy_can_fire, falling_bullet};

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
    pub(super) shot_delay: f32,
    hold_left: f32,
    shots_in_burst: u8,
    pub(super) reward: Option<Loot>,
}

impl Enemy {
    pub(super) fn new(kind: EnemyKind, position: Vec2, delay: f32, reward: Option<Loot>) -> Self {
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

    pub(super) fn advance(
        &mut self,
        level: usize,
        target: Vec2,
        dt: f32,
        bullets: &mut Vec<Bullet>,
    ) {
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
        if self.shot_delay <= 0.0 && enemy_can_fire(origin, target) {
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

    pub(super) fn deploy(&mut self, target: Vec2, dt: f32) -> Option<Enemy> {
        if self.kind != EnemyKind::Carrier || self.hp == 0 || self.shots_in_burst >= 4 {
            return None;
        }
        let origin = self.position + vec2(0.0, 26.0);
        if self.position.y < HUD_HEIGHT + self.radius || !enemy_can_fire(origin, target) {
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
