use super::*;
use crate::boss::Hit;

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
fn enemies_do_not_fire_past_the_vertical_limit() {
    let mut bullets = Vec::new();
    let mut enemy = Enemy::new(
        EnemyKind::Scout,
        vec2(270.0, ENEMY_FIRE_LIMIT_Y - 20.0),
        0.0,
        None,
    );
    enemy.advance(1, START, 0.0, &mut bullets);
    assert_eq!(bullets.len(), 1);
    enemy.position.y += 15.0;
    enemy.shot_delay = 0.0;
    enemy.advance(1, START, 0.0, &mut bullets);
    assert_eq!(bullets.len(), 1);

    let mut boss = Boss::new(&STAGES[0]);
    boss.position.y = ENEMY_FIRE_LIMIT_Y;
    boss.shot_delay = 0.0;
    boss.advance(&STAGES[0], START, 0.0, &mut bullets, &mut Vec::new());
    assert_eq!(bullets.len(), 1);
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
fn scout_and_armoured_bursts_add_salvos_without_firing_from_behind() {
    for (kind, per_salvo, delay) in [(EnemyKind::Scout, 2, 0.19), (EnemyKind::Armoured, 3, 0.18)] {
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
        game.hostile
            .iter()
            .all(|shot| shot.velocity.y > 0.0 && shot.position.y < START.y && shot.fuse.is_none())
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
