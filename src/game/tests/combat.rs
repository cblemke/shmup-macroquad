use super::*;
use crate::equipment::FIRING_SPEED_FACTOR;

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
        game.move_player(Input::default(), 3.0);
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

    game.player.position = position - Vec2::X * 14.0;
    game.update_pickups(0.0);
    assert_eq!(game.profile.credits, 12);
    assert_eq!(game.player.weapon, 0);
    game.player.position = game.pickups[0].position;
    game.update_pickups(0.0);
    assert_eq!(game.player.weapon, 1);
}

#[test]
fn higher_weapon_levels_widen_the_fan_and_upgrade_to_four_barrels() {
    let mut game = Game::new(Profile::default());
    game.fire();
    let base_delay = game.player.shot_delay;
    assert_eq!(game.shots.len(), 1);
    game.profile.cadence = 5;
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
        if level == 2 || level == 3 {
            spreads[usize::from(level - 2)] = game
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
    game.profile.laser = 1;
    for y in [250.0, 400.0] {
        game.spawn_enemy();
        let enemy = game.enemies.last_mut().unwrap();
        enemy.position = vec2(START.x, y);
        enemy.hp = 100;
    }
    game.update_attack(true, 0.0);
    let damage = game.profile.laser_damage();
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
    game.profile.laser = 1;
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
fn max_rank_laser_reaches_every_target_in_line() {
    let mut game = Game::new(Profile {
        laser: MAX_SPECIAL_RANK,
        ..Profile::default()
    });
    game.boss = Some(Boss::new(game.stage()));
    for y in [250.0, 400.0] {
        game.enemies
            .push(Enemy::new(EnemyKind::Scout, vec2(START.x, y), 0.0, None));
    }
    let health = game.boss.as_ref().unwrap().hp;
    game.update_attack(true, 0.0);
    assert_eq!(game.laser.unwrap().end_y, HUD_HEIGHT);
    let damage = game.profile.laser_damage();
    assert!(
        game.enemies
            .iter()
            .all(|enemy| enemy.hp == 2 * HP_UNIT - damage)
    );
    assert_eq!(game.boss.as_ref().unwrap().hp, health - damage);
}

#[test]
fn missile_pairs_use_a_separate_slower_cadence() {
    let mut game = Game::new(Profile::default());
    game.profile.missiles = 1;
    game.update_attack(true, 0.0);
    assert_eq!(game.shots.iter().filter(|shot| shot.missile).count(), 2);
    let bullet_interval = game.profile.shot_interval();
    game.move_player(Input::default(), bullet_interval);
    game.update_attack(true, bullet_interval);
    assert_eq!(game.shots.iter().filter(|shot| shot.missile).count(), 2);
    assert_eq!(game.shots.iter().filter(|shot| !shot.missile).count(), 2);
    game.update_attack(true, game.profile.missile_interval());
    assert_eq!(game.shots.iter().filter(|shot| shot.missile).count(), 4);
    let basic = game.profile;
    game.profile.missiles = MAX_SPECIAL_RANK;
    assert!(game.profile.missile_interval() < basic.missile_interval());
    assert!(game.profile.missile_speed() > basic.missile_speed());
    assert!(game.profile.missile_damage() > basic.missile_damage());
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
