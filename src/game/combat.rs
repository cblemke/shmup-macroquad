use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::boss::{Boss, Hit};
use crate::equipment::{FIRING_SPEED_FACTOR, MAX_WEAPON};
use crate::input::Input;
use crate::profile::MAX_SPECIAL_RANK;

use super::{
    DEATH_DRAMA_TIME, EnemyKind, FrameAudio, Game, HEIGHT, HUD_HEIGHT, Loot, Mode, Phase, Pickup,
    SALVAGE_TIME, START, WIDTH,
};

pub const PLAYER_RADIUS: f32 = 7.5;
pub const ENEMY_FIRE_LIMIT_Y: f32 = HEIGHT * 0.72;
pub(super) const RESPAWN_DELAY: f32 = 0.55;
const RESPAWN_INVULNERABILITY: f32 = 2.4;
pub(super) const LASER_INTERVAL: f32 = 0.20;
const LASER_RADIUS: f32 = 4.0;

#[derive(Clone, Copy)]
pub struct Bullet {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub fuse: Option<f32>,
    pub missile: bool,
}

impl Bullet {
    pub(super) fn new(position: Vec2, velocity: Vec2, radius: f32) -> Self {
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

impl Game {
    pub(super) fn move_player(&mut self, input: Input, dt: f32) {
        self.player.shot_delay = (self.player.shot_delay - dt).max(0.0);
        self.player.invulnerable = (self.player.invulnerable - dt).max(0.0);
        self.player.respawn = (self.player.respawn - dt).max(0.0);
        self.player.shield_time = (self.player.shield_time - dt).max(0.0);
        self.player.boosting = false;
        if self.player.respawn > 0.0 {
            return;
        }
        let mut travel = self
            .player
            .travel(input.movement, input.boost, dt, &self.profile);
        if self.phase == Phase::Playing && input.fire {
            travel *= FIRING_SPEED_FACTOR;
        }
        let margin = self.boss.as_ref().map_or(0.0, Boss::arena_margin) + 20.0;
        self.player.position = (self.player.position + travel).clamp(
            vec2(margin, HUD_HEIGHT + 22.0),
            vec2(WIDTH - margin, HEIGHT - 23.0),
        );
    }

    pub(super) fn update_attack(&mut self, held: bool, dt: f32) {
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
        if self.profile.laser > 0 {
            self.update_laser(origin);
        } else {
            self.laser = None;
        }
        if self.profile.missiles > 0 && self.missile_delay == 0.0 {
            for offset in [-21.0, 21.0] {
                let mut missile = Bullet::new(
                    origin + vec2(offset, 10.0),
                    vec2(0.0, -self.profile.missile_speed()),
                    6.0,
                );
                missile.missile = true;
                self.shots.push(missile);
            }
            self.audio.shot = true;
            self.missile_delay = self.profile.missile_interval();
        }
    }

    pub(super) fn fire(&mut self) {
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
            let spread = if self.player.weapon >= 3 {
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

    pub(super) fn update_laser(&mut self, origin: Vec2) {
        let damage = if self.laser_delay == 0.0 {
            self.laser_delay = LASER_INTERVAL;
            self.profile.laser_damage()
        } else {
            0
        };
        let beam = Bullet::new(vec2(origin.x, HUD_HEIGHT), Vec2::ZERO, LASER_RADIUS);
        if self.profile.laser == MAX_SPECIAL_RANK {
            self.laser = Some(Laser {
                origin,
                end_y: HUD_HEIGHT,
            });
            if damage > 0 {
                for enemy in &mut self.enemies {
                    if enemy.hp > 0
                        && laser_contact_y(origin, enemy.position, enemy.radius).is_some()
                    {
                        enemy.hp = enemy.hp.saturating_sub(damage);
                        enemy.flash = 0.13;
                    }
                }
                if let Some(boss) = &mut self.boss {
                    boss_hit(
                        boss,
                        origin,
                        &beam,
                        damage,
                        &mut self.bursts,
                        &mut self.audio,
                    );
                }
            }
            return;
        }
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
        if damage == 0 {
            return;
        }
        if boss_hit_y.is_some()
            && let Some(boss) = &mut self.boss
        {
            // Una vez elegido el jefe, se mantienen las reglas de sus puntos débiles.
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

    pub(super) fn update_shots(&mut self, dt: f32) {
        let damage_per_bullet = self.profile.bullet_damage();
        let missile_damage = self.profile.missile_damage();
        self.shots.retain_mut(|bullet| {
            let damage = if bullet.missile {
                missile_damage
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
                if enemy.position.y <= ENEMY_FIRE_LIMIT_Y && enemy.position.y + 10.0 < target.y {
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

    pub(super) fn update_hazards(
        &mut self,
        previous_position: Vec2,
        dt: f32,
        shield_at_start: bool,
    ) {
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

    pub(super) fn take_hit(&mut self, shield_at_start: bool) {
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

    pub(super) fn update_bursts(&mut self, dt: f32) {
        self.bursts.retain_mut(|burst| {
            burst.elapsed += dt;
            burst.elapsed < 0.65
        });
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

pub(super) fn add_second_salvo(bullets: &mut Vec<Bullet>, first_shot: usize) {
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

pub(crate) fn enemy_can_fire(origin: Vec2, target: Vec2) -> bool {
    origin.y > HUD_HEIGHT && origin.y <= ENEMY_FIRE_LIMIT_Y && origin.y + 16.0 < target.y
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
