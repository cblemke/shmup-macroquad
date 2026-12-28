use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::input::Input;

pub const WIDTH: f32 = 540.0;
pub const HEIGHT: f32 = 760.0;
pub const HUD_HEIGHT: f32 = 66.0;
pub const PLAYER_RADIUS: f32 = 10.0;

const START: Vec2 = vec2(WIDTH / 2.0, HEIGHT - 76.0);
const MAX_SHIELDS: u8 = 2;
const SALVAGE_TIME: f32 = 6.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Title,
    Playing,
    Paused,
    Salvage,
    Shop,
    Defeat,
    Victory,
}

#[derive(Clone, Copy)]
pub enum Upgrade {
    Cadence,
    Twin,
    Spread,
    Shield,
}

impl Upgrade {
    pub const SHOP: [Self; 4] = [Self::Cadence, Self::Twin, Self::Spread, Self::Shield];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cadence => "Cadencia",
            Self::Twin => "Cañón doble",
            Self::Spread => "Apertura",
            Self::Shield => "Escudo",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Cadence => "Reduce la espera entre disparos",
            Self::Twin => "Añade dos disparos rectos laterales",
            Self::Spread => "Añade dos disparos diagonales",
            Self::Shield => "Absorbe un impacto",
        }
    }

    pub fn price(self) -> u32 {
        match self {
            Self::Cadence => 30,
            Self::Twin => 45,
            Self::Spread => 55,
            Self::Shield => 25,
        }
    }
}

pub struct Player {
    pub position: Vec2,
    pub lives: u8,
    pub shields: u8,
    pub invulnerable: f32,
    pub respawn: f32,
    cadence: bool,
    twin: bool,
    spread: bool,
    shot_delay: f32,
}

impl Player {
    fn new() -> Self {
        Self {
            position: START,
            lives: 3,
            shields: 0,
            invulnerable: 0.0,
            respawn: 0.0,
            cadence: false,
            twin: false,
            spread: false,
            shot_delay: 0.0,
        }
    }

    pub fn has_upgrade(&self, upgrade: Upgrade) -> bool {
        match upgrade {
            Upgrade::Cadence => self.cadence,
            Upgrade::Twin => self.twin,
            Upgrade::Spread => self.spread,
            Upgrade::Shield => self.shields == MAX_SHIELDS,
        }
    }

    fn equip(&mut self, upgrade: Upgrade) {
        match upgrade {
            Upgrade::Cadence => self.cadence = true,
            Upgrade::Twin => self.twin = true,
            Upgrade::Spread => self.spread = true,
            Upgrade::Shield => self.shields = (self.shields + 1).min(MAX_SHIELDS),
        }
    }
}

pub struct Bullet {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
}

impl Bullet {
    fn new(position: Vec2, velocity: Vec2, radius: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
        }
    }

    fn in_bounds(&self) -> bool {
        (-28.0..=WIDTH + 28.0).contains(&self.position.x)
            && (HUD_HEIGHT - 32.0..=HEIGHT + 28.0).contains(&self.position.y)
    }
}

pub struct Enemy {
    pub position: Vec2,
    pub radius: f32,
    pub hp: u8,
    pub flash: f32,
    pub armoured: bool,
    origin_x: f32,
    age: f32,
    shot_delay: f32,
    reward: Option<Upgrade>,
}

pub struct Boss {
    pub position: Vec2,
    pub radius: f32,
    pub hp: u16,
    pub max_hp: u16,
    pub flash: f32,
    pub shot_delay: f32,
    volley: u32,
}

impl Boss {
    pub fn new(level: usize) -> Self {
        let hp = [64, 144][level - 1];
        Self {
            position: vec2(WIDTH / 2.0, 157.0),
            radius: 49.0,
            hp,
            max_hp: hp,
            flash: 0.0,
            shot_delay: 1.65,
            volley: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Loot {
    Credits(u32),
    Upgrade(Upgrade),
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

pub struct Game {
    pub phase: Phase,
    pub player: Player,
    pub level: usize,
    pub credits: u32,
    pub collected: u32,
    pub enemies: Vec<Enemy>,
    pub boss: Option<Boss>,
    pub shots: Vec<Bullet>,
    pub hostile: Vec<Bullet>,
    pub pickups: Vec<Pickup>,
    pub bursts: Vec<Burst>,
    pub selected: usize,
    pub message: &'static str,
    pub message_time: f32,
    pub level_time: f32,
    pub salvage_left: f32,
    pub spawned: usize,
    spawn_delay: f32,
    boss_delay: f32,
    resume_phase: Phase,
}

impl Game {
    pub fn new() -> Self {
        Self {
            phase: Phase::Title,
            player: Player::new(),
            level: 1,
            credits: 0,
            collected: 0,
            enemies: Vec::new(),
            boss: None,
            shots: Vec::new(),
            hostile: Vec::new(),
            pickups: Vec::new(),
            bursts: Vec::new(),
            selected: 0,
            message: "",
            message_time: 0.0,
            level_time: 0.0,
            salvage_left: 0.0,
            spawned: 0,
            spawn_delay: 0.9,
            boss_delay: 1.8,
            resume_phase: Phase::Playing,
        }
    }

    pub fn update(&mut self, input: Input, dt: f32) {
        match self.phase {
            Phase::Title | Phase::Defeat | Phase::Victory => {
                if input.confirm {
                    *self = Self::new();
                    self.start_level(1);
                } else if self.phase == Phase::Defeat {
                    self.update_bursts(dt);
                }
            }
            Phase::Shop => self.update_shop(input),
            Phase::Paused => {
                if input.menu || input.confirm {
                    self.phase = self.resume_phase;
                }
            }
            Phase::Playing | Phase::Salvage => {
                if input.menu {
                    self.resume_phase = self.phase;
                    self.phase = Phase::Paused;
                } else {
                    self.update_flight(input, dt);
                }
            }
        }
    }

    fn start_level(&mut self, level: usize) {
        self.level = level;
        self.phase = Phase::Playing;
        self.level_time = 0.0;
        self.spawned = 0;
        self.spawn_delay = 0.95;
        self.boss_delay = 1.8;
        self.player.position = START;
        self.player.shot_delay = 0.0;
        self.player.respawn = 0.0;
        self.player.invulnerable = 0.0;
        self.shots.clear();
        self.hostile.clear();
        self.enemies.clear();
        self.boss = None;
        self.pickups.clear();
        self.bursts.clear();
        self.message_time = 0.0;
    }

    fn update_shop(&mut self, input: Input) {
        let entries = Upgrade::SHOP.len() + 1;
        self.selected = (self.selected as i32 + input.navigate).rem_euclid(entries as i32) as usize;
        if input.confirm && self.selected == Upgrade::SHOP.len() {
            self.start_level(2);
        } else if input.confirm {
            let upgrade = Upgrade::SHOP[self.selected];
            self.message = if self.player.has_upgrade(upgrade) {
                "Ya está al máximo"
            } else if self.credits < upgrade.price() {
                "No tienes suficientes puntos"
            } else {
                self.credits -= upgrade.price();
                self.player.equip(upgrade);
                "Mejora instalada"
            };
        }
    }

    pub fn wave_size(&self) -> usize {
        [14, 20][self.level - 1]
    }

    fn update_flight(&mut self, input: Input, dt: f32) {
        self.update_bursts(dt);
        self.message_time = (self.message_time - dt).max(0.0);
        self.move_player(input.movement, dt);
        self.update_pickups(dt);

        if self.phase == Phase::Salvage {
            self.salvage_left -= dt;
            if self.salvage_left <= 0.0 {
                self.phase = if self.level == 1 {
                    Phase::Shop
                } else {
                    Phase::Victory
                };
                self.selected = 0;
                self.message = "";
            }
            return;
        }

        self.level_time += dt;
        self.update_wave(dt);
        if input.fire && self.player.respawn == 0.0 && self.player.shot_delay == 0.0 {
            self.fire();
        }
        self.update_shots(dt);
        if self.phase == Phase::Playing {
            self.update_hazards(dt);
        }
    }

    fn move_player(&mut self, movement: Vec2, dt: f32) {
        self.player.shot_delay = (self.player.shot_delay - dt).max(0.0);
        self.player.invulnerable = (self.player.invulnerable - dt).max(0.0);
        self.player.respawn = (self.player.respawn - dt).max(0.0);
        if self.player.respawn > 0.0 {
            return;
        }
        self.player.position += movement * (306.0 * dt);
        self.player.position = self.player.position.clamp(
            vec2(20.0, HUD_HEIGHT + 22.0),
            vec2(WIDTH - 20.0, HEIGHT - 23.0),
        );
    }

    fn fire(&mut self) {
        self.player.shot_delay = if self.player.cadence { 0.115 } else { 0.205 };
        let origin = self.player.position - vec2(0.0, 17.0);
        let forward = vec2(0.0, -610.0);
        self.shots.push(Bullet::new(origin, forward, 4.0));
        for side in [-1.0, 1.0] {
            if self.player.twin {
                self.shots
                    .push(Bullet::new(origin + vec2(side * 13.0, 5.0), forward, 3.0));
            }
            if self.player.spread {
                self.shots
                    .push(Bullet::new(origin, vec2(side * 173.0, -585.0), 3.0));
            }
        }
    }

    fn update_wave(&mut self, dt: f32) {
        if self.spawned < self.wave_size() {
            self.spawn_delay -= dt;
            if self.spawn_delay <= 0.0 {
                self.spawn_enemy();
                self.spawn_delay += [0.83, 0.64][self.level - 1];
            }
        } else if self.enemies.is_empty() && self.boss.is_none() {
            self.boss_delay -= dt;
            if self.boss_delay <= 0.0 {
                self.boss = Some(Boss::new(self.level));
            }
        }

        let target = self.player.position;
        for enemy in &mut self.enemies {
            enemy.age += dt;
            enemy.flash = (enemy.flash - dt).max(0.0);
            let speed = if enemy.armoured { 104.0 } else { 134.0 };
            enemy.position.y += (speed + 19.0 * (self.level - 1) as f32) * dt;
            enemy.position.x = enemy.origin_x + (enemy.age * 2.1).sin() * 28.0;
            enemy.shot_delay -= dt;
            if enemy.shot_delay <= 0.0 && enemy.position.y < HEIGHT - 152.0 {
                let origin = enemy.position + vec2(0.0, 14.0);
                let angle = ((target.x - origin.x) / (target.y - origin.y).max(120.0)).atan();
                let speed = [190.0, 234.0][self.level - 1];
                self.hostile
                    .push(falling_bullet(origin, angle * 0.72, speed, 5.0));
                if enemy.armoured && self.level == 2 {
                    self.hostile
                        .push(falling_bullet(origin, angle * 0.72 + 0.31, speed, 5.0));
                }
                enemy.shot_delay += 2.5;
            }
        }
        self.enemies
            .retain(|enemy| enemy.position.y < HEIGHT + 36.0);

        if let Some(boss) = &mut self.boss {
            boss.flash = (boss.flash - dt).max(0.0);
            boss.shot_delay -= dt;
            if boss.shot_delay <= 0.0 {
                boss.volley += 1;
                let origin = boss.position + vec2(0.0, 40.0);
                if self.level == 2 && boss.volley % 2 == 0 {
                    let gap = (boss.volley as usize / 2 * 3) % 8;
                    for lane in 0..10 {
                        if lane != gap && lane != gap + 1 {
                            let position = vec2(31.0 + lane as f32 * 53.0, origin.y);
                            self.hostile.push(falling_bullet(position, 0.0, 247.0, 7.0));
                        }
                    }
                } else {
                    let target_angle =
                        ((target.x - origin.x) / (target.y - origin.y).max(130.0)).atan();
                    let wings = if self.level == 2 { 4 } else { 2 };
                    for index in -wings..=wings {
                        let angle = index as f32 * 0.225 + target_angle * 0.63;
                        let speed = [210.0, 238.0][self.level - 1];
                        self.hostile.push(falling_bullet(origin, angle, speed, 7.0));
                    }
                }
                boss.shot_delay += [1.32, 1.0][self.level - 1];
            }
        }
    }

    fn spawn_enemy(&mut self) {
        let lanes = [4, 2, 6, 1, 5, 3, 7, 0, 4, 6, 2, 7, 1, 5, 0, 6, 3, 5, 2, 4];
        let index = self.spawned;
        let x = 56.0 + lanes[index] as f32 * 61.0;
        let armoured = index % 4 == 2 || (self.level == 2 && index % 4 == 0);
        let reward = match index {
            0 | 13 => Some(Upgrade::Cadence),
            3 | 16 => Some(Upgrade::Twin),
            6 | 19 => Some(Upgrade::Spread),
            9 | 11 => Some(Upgrade::Shield),
            _ => None,
        };
        self.enemies.push(Enemy {
            position: vec2(x, HUD_HEIGHT - 22.0),
            origin_x: x,
            radius: if armoured { 21.0 } else { 15.0 },
            hp: if armoured { 5 } else { 2 },
            armoured,
            age: 0.0,
            flash: 0.0,
            shot_delay: 1.24 + (index % 3) as f32 * 0.24,
            reward,
        });
        self.spawned += 1;
    }

    fn update_shots(&mut self, dt: f32) {
        let mut boss_defeated = false;
        self.shots.retain_mut(|bullet| {
            let before = bullet.position;
            bullet.position += bullet.velocity * dt;
            for enemy in &mut self.enemies {
                if enemy.hp > 0 && shot_hits(before, bullet, enemy.position, enemy.radius) {
                    enemy.hp -= 1;
                    enemy.flash = 0.13;
                    return false;
                }
            }
            if let Some(boss) = &mut self.boss
                && boss.hp > 0
                && shot_hits(before, bullet, boss.position, boss.radius)
            {
                boss.hp -= 1;
                boss.flash = 0.10;
                boss_defeated = boss.hp == 0;
                return false;
            }
            bullet.in_bounds()
        });

        self.enemies.retain(|enemy| {
            if enemy.hp > 0 {
                return true;
            }
            self.bursts
                .push(Burst::new(enemy.position, enemy.radius + 13.0, RED));
            let amount = if enemy.armoured { 20 } else { 12 };
            self.pickups
                .push(Pickup::new(enemy.position, Loot::Credits(amount)));
            if let Some(reward) = enemy.reward {
                let position = enemy.position + vec2(21.0, 6.0);
                self.pickups
                    .push(Pickup::new(position, Loot::Upgrade(reward)));
            }
            false
        });

        if boss_defeated && let Some(boss) = self.boss.take() {
            self.bursts.push(Burst::new(boss.position, 107.0, RED));
            for offset in [-42.0, 0.0, 42.0] {
                let position = boss.position + vec2(offset, 30.0);
                self.pickups.push(Pickup::new(position, Loot::Credits(20)));
            }
            self.shots.clear();
            self.hostile.clear();
            self.phase = Phase::Salvage;
            self.salvage_left = SALVAGE_TIME;
            self.message_time = 0.0;
        }
    }

    fn update_hazards(&mut self, dt: f32) {
        let vulnerable = self.player.invulnerable == 0.0 && self.player.respawn == 0.0;
        let position = self.player.position;
        let mut hit = false;
        self.hostile.retain_mut(|bullet| {
            let before = bullet.position;
            bullet.position += bullet.velocity * dt;
            if vulnerable && shot_hits(before, bullet, position, PLAYER_RADIUS) {
                hit = true;
                return false;
            }
            bullet.in_bounds()
        });

        if vulnerable
            && (hit
                || self
                    .enemies
                    .iter()
                    .any(|enemy| touching(position, PLAYER_RADIUS, enemy.position, enemy.radius))
                || self.boss.as_ref().is_some_and(|boss| {
                    touching(position, PLAYER_RADIUS, boss.position, boss.radius)
                }))
        {
            self.take_hit();
        }
    }

    fn take_hit(&mut self) {
        if self.player.shields > 0 {
            self.player.shields -= 1;
            self.player.invulnerable = 0.85;
            self.bursts
                .push(Burst::new(self.player.position, 35.0, SKYBLUE));
            self.message = "Impacto absorbido";
            self.message_time = 1.3;
            return;
        }

        self.player.lives -= 1;
        self.bursts
            .push(Burst::new(self.player.position, 51.0, RED));
        self.player.respawn = 0.55;
        self.hostile.clear();
        if self.player.lives == 0 {
            self.phase = Phase::Defeat;
        } else {
            self.player.position = START;
            self.player.invulnerable = 2.4;
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        self.pickups.retain_mut(|pickup| {
            pickup.age += dt;
            pickup.position.y += 53.0 * dt;
            if self.player.respawn == 0.0 {
                let distance = self.player.position.distance(pickup.position);
                if distance < 20.0 {
                    let amount = match pickup.loot {
                        Loot::Credits(amount) => amount,
                        Loot::Upgrade(upgrade) if self.player.has_upgrade(upgrade) => {
                            self.message = "Mejora repetida: +12 puntos";
                            self.message_time = 1.7;
                            12
                        }
                        Loot::Upgrade(upgrade) => {
                            self.player.equip(upgrade);
                            self.message = upgrade.label();
                            self.message_time = 1.7;
                            0
                        }
                    };
                    self.credits += amount;
                    self.collected += amount;
                    return false;
                }
                if distance < 55.0 {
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

fn falling_bullet(position: Vec2, angle: f32, speed: f32, radius: f32) -> Bullet {
    Bullet::new(position, vec2(angle.sin(), angle.cos()) * speed, radius)
}

fn touching(a: Vec2, radius_a: f32, b: Vec2, radius_b: f32) -> bool {
    a.distance_squared(b) <= (radius_a + radius_b).powi(2)
}

fn shot_hits(before: Vec2, bullet: &Bullet, center: Vec2, radius: f32) -> bool {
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

    #[test]
    fn shield_absorbs_a_hit_and_only_three_unshielded_hits_end_the_game() {
        let mut game = Game::new();
        game.start_level(1);
        game.player.equip(Upgrade::Shield);
        let hit_player = |game: &mut Game| {
            game.hostile
                .push(Bullet::new(game.player.position, Vec2::ZERO, 5.0));
            game.update_hazards(0.0);
        };

        hit_player(&mut game);
        assert_eq!(game.player.lives, 3);
        assert_eq!(game.player.shields, 0);
        hit_player(&mut game);
        assert_eq!(game.player.lives, 3);

        for remaining in (0..3).rev() {
            game.move_player(Vec2::ZERO, 3.0);
            hit_player(&mut game);
            assert_eq!(game.player.lives, remaining);
        }
        assert!(game.phase == Phase::Defeat);
        assert!(game.player.respawn > 0.0);
    }

    #[test]
    fn enemy_hit_creates_loot_that_must_be_collected() {
        let mut game = Game::new();
        game.start_level(1);
        game.spawn_enemy();
        let enemy = &mut game.enemies[0];
        enemy.position = vec2(270.0, 340.0);
        let position = enemy.position;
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
        assert_eq!(game.credits, 0);
        assert_eq!(game.pickups.len(), 2);

        game.player.position = position;
        game.update_pickups(0.0);
        assert_eq!(game.credits, 12);
        game.player.position = game.pickups[0].position;
        game.update_pickups(0.0);
        assert!(game.player.has_upgrade(Upgrade::Cadence));
    }

    #[test]
    fn bosses_gate_progress_and_shop_buys_are_preserved_into_sector_two() {
        let mut game = Game::new();
        game.start_level(1);
        let finish_sector = |game: &mut Game| {
            game.spawned = game.wave_size();
            game.update_wave(2.0);
            let boss = game.boss.as_mut().expect("finished waves spawn the boss");
            let fixed_position = boss.position;
            boss.hp = 1;
            game.update_wave(2.0);
            assert_eq!(game.boss.as_ref().unwrap().position, fixed_position);
            assert!(!game.hostile.is_empty());
            game.shots
                .push(Bullet::new(fixed_position, Vec2::ZERO, 4.0));
            game.update_shots(0.0);
            assert!(game.hostile.is_empty());
            assert!(game.phase == Phase::Salvage);
            game.update(Input::default(), SALVAGE_TIME);
        };
        let confirm = Input {
            confirm: true,
            ..Default::default()
        };

        finish_sector(&mut game);
        assert!(game.phase == Phase::Shop);
        game.update(confirm, 0.0);
        assert!(!game.player.has_upgrade(Upgrade::Cadence));
        game.credits = 100;
        game.update(confirm, 0.0);
        game.update(confirm, 0.0);
        assert_eq!(game.credits, 70);
        game.update(
            Input {
                navigate: -1,
                ..Default::default()
            },
            0.0,
        );
        game.update(confirm, 0.0);
        assert_eq!(game.level, 2);
        assert_eq!(game.credits, 70);
        assert!(game.player.has_upgrade(Upgrade::Cadence));
        assert!(game.pickups.is_empty());
        finish_sector(&mut game);
        assert!(game.phase == Phase::Victory);
    }

    #[test]
    fn each_weapon_upgrade_changes_the_shot() {
        let mut game = Game::new();
        game.fire();
        let base_delay = game.player.shot_delay;
        assert_eq!(game.shots.len(), 1);
        assert_eq!(game.shots[0].velocity.x, 0.0);
        game.shots.clear();
        game.player.equip(Upgrade::Cadence);
        game.player.equip(Upgrade::Twin);
        game.player.equip(Upgrade::Spread);
        game.fire();
        assert!(game.player.shot_delay < base_delay);
        assert_eq!(
            game.shots
                .iter()
                .filter(|shot| shot.velocity.x == 0.0)
                .count(),
            3
        );
        assert_eq!(
            game.shots
                .iter()
                .filter(|shot| shot.velocity.x != 0.0)
                .count(),
            2
        );
    }
}
