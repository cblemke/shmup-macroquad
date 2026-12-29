use macroquad::prelude::vec2;

use crate::boss::Boss;
use crate::stage::BossForm;

use super::combat::add_second_salvo;
use super::{Enemy, EnemyKind, Game, HEIGHT, HUD_HEIGHT, Loot, Mode, WIDTH};

pub(super) const RIVAL_ESCORT_INTERVAL: f32 = 12.0;

impl Game {
    pub(super) fn update_wave(&mut self, dt: f32) {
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

    pub(super) fn spawn_enemy(&mut self) {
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
}
