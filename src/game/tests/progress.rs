use super::*;

#[test]
fn temporary_powerups_need_no_purchase_and_specials_survive_death() {
    let mut game = Game::new(Profile {
        credits: 100_000,
        ..Default::default()
    });
    game.start_level(1);
    for _ in 0..MAX_WEAPON {
        collect(&mut game, Loot::Weapon);
    }
    assert_eq!(game.player.weapon, MAX_WEAPON);
    collect(&mut game, Loot::Weapon);
    assert_eq!(game.profile.credits, 100_012);
    assert!(game.shots.is_empty() && game.laser.is_none());
    let confirm = Input {
        confirm: true,
        ..Default::default()
    };
    game.open_shop(1);
    for (index, upgrade) in ShopUpgrade::ITEMS.into_iter().enumerate() {
        if matches!(upgrade, ShopUpgrade::Laser | ShopUpgrade::Missiles) {
            game.selected = index;
            let before = game.profile.credits;
            for _ in 0..=MAX_SPECIAL_RANK {
                game.update(confirm, 0.0);
            }
            assert_eq!(upgrade.rank(&game.profile), Some(MAX_SPECIAL_RANK));
            assert!(game.profile.credits < before);
        }
    }
    game.start_level(1);
    game.take_hit(false);
    game.move_player(Input::default(), RESPAWN_DELAY);
    game.update_attack(true, 0.0);
    assert_eq!(game.player.weapon, 0);
    assert!(game.laser.is_some());
    assert_eq!(game.shots.iter().filter(|shot| shot.missile).count(), 2);

    game.phase = Phase::Defeat;
    game.update(confirm, 0.0);
    assert_eq!(game.profile.laser, MAX_SPECIAL_RANK);
    assert_eq!(game.profile.missiles, MAX_SPECIAL_RANK);
}

#[test]
fn fuel_only_drains_during_boost_and_a_shop_can_refuel_once() {
    let mut game = Game::new(Profile::default());
    let base_travel = game.player.travel(Vec2::X, false, 0.5, &game.profile).x;
    game.profile.speed = 1;
    assert!(game.player.travel(Vec2::X, false, 0.5, &game.profile).x > base_travel);
    collect(&mut game, Loot::Fuel);
    assert_eq!(game.player.fuel, 1.6);
    game.player.travel(Vec2::ZERO, true, 1.0, &game.profile);
    assert_eq!(game.player.fuel, 1.6);
    let normal = game.player.travel(Vec2::X, false, 1.0, &game.profile).x;
    assert!(game.player.travel(Vec2::X, true, 1.0, &game.profile).x > normal);
    assert!(game.player.boosting);
    game.player.travel(Vec2::X, true, 2.0, &game.profile);
    assert_eq!(game.player.fuel, 0.0);
    assert_eq!(
        game.player.travel(Vec2::X, true, 1.0, &game.profile).x,
        normal
    );
    assert!(!game.player.boosting);

    game.profile.credits = 100;
    game.profile.tank = 4;
    game.open_shop(2);
    game.selected = ShopUpgrade::ITEMS
        .iter()
        .position(|item| matches!(item, ShopUpgrade::Refuel))
        .unwrap();
    let confirm = Input {
        confirm: true,
        ..Default::default()
    };
    game.update(confirm, 0.0);
    game.update(confirm, 0.0);
    let half = game.profile.max_fuel() / 2.0;
    assert_eq!(game.player.fuel, half);
    assert_eq!(game.profile.credits, 70);
    game.selected = ShopUpgrade::ITEMS.len();
    game.update(confirm, 0.0);
    assert_eq!(game.player.fuel, half);
    game.open_shop(3);
    game.selected = ShopUpgrade::ITEMS
        .iter()
        .position(|item| matches!(item, ShopUpgrade::Refuel))
        .unwrap();
    game.update(confirm, 0.0);
    assert_eq!(game.player.fuel, game.profile.max_fuel());
    assert_eq!(game.profile.credits, 40);
}

#[test]
fn permanent_ranks_stop_at_twenty_and_survive_a_new_attempt() {
    let mut game = Game::new(Profile::default());
    game.open_shop(1);
    game.profile.credits = 100_000;
    let confirm = Input {
        confirm: true,
        ..Default::default()
    };
    for index in 0..=4 {
        game.selected = index;
        for _ in 0..crate::profile::MAX_RANK {
            game.update(confirm, 0.0);
        }
        let balance = game.profile.credits;
        game.update(confirm, 0.0);
        assert_eq!(game.profile.credits, balance);
    }
    let profile = game.profile;
    assert_eq!(
        [
            profile.cadence,
            profile.damage,
            profile.speed,
            profile.tank,
            profile.magnet
        ],
        [crate::profile::MAX_RANK; 5]
    );
    assert!(profile.bullet_damage() > Profile::default().bullet_damage());
    game.player.armour = true;
    game.player.fuel = 1.0;
    game.player.weapon = 3;
    game.phase = Phase::Defeat;
    game.update(confirm, 0.0);
    assert_eq!(game.profile, profile);
    assert!(game.phase == Phase::Shop && game.shop_next_level == 1);
    assert!(!game.player.armour);
    assert_eq!(game.player.weapon, 0);
    assert_eq!(game.player.fuel, 0.0);
}

#[test]
fn restoring_requires_confirmation_and_a_successful_save() {
    let profile = Profile {
        credits: 500,
        cadence: 10,
        magnet: 4,
        laser: 2,
        ..Default::default()
    };
    let mut game = Game::new(profile);
    let reset_click = Input {
        click: Some(vec2(
            TITLE_RESTORE_BUTTON.x + 1.0,
            TITLE_RESTORE_BUTTON.y + 1.0,
        )),
        ..Default::default()
    };
    let confirm = Input {
        confirm: true,
        ..Default::default()
    };
    game.update(reset_click, 0.0);
    assert!(game.phase == Phase::Restore);
    assert!(!game.restore_requested);
    game.update(confirm, 0.0);
    assert!(game.phase == Phase::Title);
    assert_eq!(game.profile, profile);

    game.update(
        Input {
            restore: true,
            ..Default::default()
        },
        0.0,
    );
    game.update(
        Input {
            navigate: 1,
            confirm: true,
            ..Default::default()
        },
        0.0,
    );
    assert!(game.restore_requested);
    game.finish_restore(false);
    assert_eq!(game.profile, profile);
    assert!(game.phase == Phase::Restore);
    game.update(confirm, 0.0);
    assert!(game.restore_requested);
    game.finish_restore(true);
    assert!(game.phase == Phase::Title);
    assert_eq!(game.profile, Profile::default());
    assert_eq!(game.level, 1);
    assert!(!game.restore_requested);
}

#[test]
fn ten_timed_sectors_have_bosses_and_only_the_last_ends_in_victory() {
    let mut game = Game::new(Profile::default());
    game.start_level(1);
    game.profile.damage = 20;
    let confirm = Input {
        confirm: true,
        ..Default::default()
    };

    for level in 1..=STAGES.len() {
        assert_eq!(game.level, level);
        let stage = game.stage();
        game.spawned = stage.wave_size;
        game.level_time = stage.boss_after - 0.1;
        game.update_wave(2.0);
        assert!(game.boss.is_none());
        game.level_time = stage.boss_after;
        game.update_wave(BOSS_ENTRY_DELAY);
        let boss = game
            .boss
            .as_mut()
            .expect("the boss enters after the wave and minimum time");
        let fixed_position = boss.position;
        boss.hp = 1;
        game.update_wave(2.0);
        if level < 8 {
            assert_eq!(game.boss.as_ref().unwrap().position, fixed_position);
        }
        assert!(!game.hostile.is_empty());

        // Haz las transiciones de combate reales, incluso en los jefes con varias piezas.
        for _ in 0..500 {
            let Some(boss) = &mut game.boss else { break };
            let stage = &STAGES[level - 1];
            boss.advance(stage, Vec2::ZERO, 0.1, &mut game.hostile, &mut game.enemies);
            let mut target = boss.position;
            if let Some((core, _, open)) = boss.core() {
                if !open {
                    continue;
                }
                target = core;
            }
            if let Some(arms) = boss.arms()
                && let Some(index) = arms.iter().position(|&hp| hp > 0)
            {
                target = boss.arm(index).0;
            }
            game.shots.push(Bullet::new(target, Vec2::ZERO, 4.0));
            game.update_shots(0.0);
        }
        assert!(game.hostile.is_empty());
        assert!(game.phase == Phase::Salvage);
        game.update(Input::default(), SALVAGE_TIME);

        if level < STAGES.len() {
            assert!(game.phase == Phase::Shop);
            if level == 1 {
                game.update(confirm, 0.0);
                assert_eq!(game.profile.cadence, 0);
                game.profile.credits = ShopUpgrade::Cadence.price(&game.profile);
                game.update(confirm, 0.0);
                game.update(confirm, 0.0);
                assert_eq!(game.profile.credits, 0);
                assert_eq!(game.profile.cadence, 1);
            }
            game.update(
                Input {
                    navigate: -1,
                    ..Default::default()
                },
                0.0,
            );
            game.update(confirm, 0.0);
            assert!(game.profile.cadence > 0);
            assert!(game.pickups.is_empty());
        } else {
            assert!(game.phase == Phase::Victory);
            assert_eq!(game.stats.bosses, 10);
        }
    }
}

#[test]
fn credits_keep_the_attempt_stats_until_returning_to_the_title() {
    let mut game = Game::new(Profile {
        credits: 500,
        ..Profile::default()
    });
    let confirm = Input {
        confirm: true,
        ..Default::default()
    };
    game.open_shop(1);
    game.update(confirm, 1.0);
    assert_eq!(game.stats.upgrades, 1);
    game.start_level(STAGES.len());
    collect(&mut game, Loot::Credits(12));
    assert_eq!(game.stats.coins, 12);
    game.enemies.push(Enemy::new(
        EnemyKind::Volatile,
        vec2(100.0, 100.0),
        0.0,
        None,
    ));
    game.enemies[0].hp = 0;
    for _ in 0..3 {
        game.update_shots(0.5);
    }
    assert_eq!(game.stats.enemies, 1);
    game.phase = Phase::Salvage;
    game.salvage_left = SALVAGE_TIME;
    game.update(Input::default(), SALVAGE_TIME);
    assert!(game.phase == Phase::Victory);
    assert_eq!(game.stats.elapsed, 1.0 + f64::from(SALVAGE_TIME));

    game.update(confirm, 0.1);
    assert!(game.phase == Phase::Victory);
    assert_eq!(game.stats.elapsed, 1.0 + f64::from(SALVAGE_TIME));
    let profile = game.profile;
    game.update(confirm, CREDITS_MIN_TIME);
    assert!(game.phase == Phase::Title);
    assert_eq!(game.stats.coins, 0);
    assert_eq!(game.profile, profile);
}

#[test]
fn free_workshop_can_equip_any_weapon_without_changing_the_campaign() {
    let profile = Profile {
        credits: 260,
        damage: 4,
        ..Profile::default()
    };
    let mut game = Game::new(profile);
    let confirm = Input {
        confirm: true,
        ..Default::default()
    };
    game.update(
        Input {
            navigate: 1,
            ..confirm
        },
        0.0,
    );
    assert!(game.phase == Phase::SectorSelect && game.mode == Mode::Free);
    game.update(
        Input {
            click: Some(sector_button(9).center()),
            ..Default::default()
        },
        0.0,
    );
    assert!(game.phase == Phase::Shop && game.shop_next_level == 10);
    for (index, upgrade) in ShopUpgrade::ITEMS.into_iter().enumerate() {
        game.selected = index;
        game.update(confirm, 0.0);
        if upgrade.rank(&game.profile).is_some() {
            assert_eq!(upgrade.rank(&game.profile), Some(1));
        }
    }
    assert_eq!(game.profile.credits, 0);
    assert!(game.player.armour && game.player.fuel > 0.0);
    game.selected = ShopUpgrade::ITEMS.len();
    for _ in game.player.weapon..MAX_WEAPON {
        game.update(confirm, 0.0);
    }
    game.selected = game.shop_launch_row();
    game.update(confirm, 0.0);
    assert_eq!((game.level, game.player.weapon), (10, MAX_WEAPON));
    game.profile.credits += 100;
    assert_eq!(game.profile_to_save(), profile);

    game.update(
        Input {
            menu: true,
            ..Default::default()
        },
        0.0,
    );
    game.update(
        Input {
            navigate: 1,
            ..confirm
        },
        0.0,
    );
    assert!(game.phase == Phase::Title);
    assert_eq!(game.profile, profile);
}
