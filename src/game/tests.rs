mod combat;
mod progress;
mod waves;

use super::*;
use crate::equipment::{HP_UNIT, MAX_WEAPON, SHIELD_TIME};
use crate::profile::MAX_SPECIAL_RANK;
use crate::stage::Attack;

use super::combat::{ENEMY_FIRE_LIMIT_Y, LASER_INTERVAL, PLAYER_RADIUS, RESPAWN_DELAY};
use super::waves::RIVAL_ESCORT_INTERVAL;

fn collect(game: &mut Game, loot: Loot) {
    game.pickups.push(Pickup::new(game.player.position, loot));
    game.update_pickups(0.0);
}

fn hit(game: &mut Game) {
    let p = game.player.position;
    game.hostile.push(Bullet::new(p, Vec2::ZERO, 5.0));
    game.update_hazards(p, 0.0, false);
}
