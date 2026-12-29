use macroquad::prelude::Vec2;

use crate::equipment::{MAX_WEAPON, SHIELD_TIME, WEAPON_NAMES};

use super::{Game, HEIGHT};

const COIN_PICKUP_RADIUS: f32 = 20.0;
const UPGRADE_PICKUP_RADIUS: f32 = COIN_PICKUP_RADIUS * 1.5;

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

impl Pickup {
    pub(super) fn new(position: Vec2, loot: Loot) -> Self {
        Self {
            position,
            loot,
            age: 0.0,
        }
    }
}

impl Game {
    pub(super) fn update_pickups(&mut self, dt: f32) {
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
                        Loot::Weapon if self.player.weapon >= MAX_WEAPON => {
                            self.message = "Arma al máximo: +12 monedas";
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
}
