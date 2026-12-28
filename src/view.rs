use macroquad::prelude::*;

use crate::art::{Art, ShipArt};
use crate::boss::{Boss, COLOSSUS_PARTS};
use crate::equipment::{MAX_WEAPON, ShopUpgrade, WEAPON_NAMES};
use crate::game::{
    CREDITS_MIN_TIME, DEATH_DRAMA_TIME, EnemyKind, Game, HEIGHT, HUD_HEIGHT, Loot, Mode,
    PAUSE_RESUME_BUTTON, PAUSE_TITLE_BUTTON, Phase, RESTORE_ACCEPT_BUTTON, RESTORE_CANCEL_BUTTON,
    TITLE_RESTORE_BUTTON, WIDTH, mode_button, sector_button,
};
use crate::profile::MAX_RANK;
use crate::stage::{Attack, STAGES};

const INK: Color = Color::from_rgba(9, 12, 24, 255);
const PANEL: Color = Color::from_rgba(16, 23, 41, 255);
const LINE: Color = Color::from_rgba(45, 59, 85, 255);
const STEEL: Color = Color::from_rgba(211, 221, 236, 255);
const MUTED: Color = Color::from_rgba(147, 164, 191, 255);
const ACCENT: Color = Color::from_rgba(106, 232, 224, 255);
const PURPLE: Color = Color::from_rgba(197, 116, 255, 255);
const GOLD: Color = Color::from_rgba(255, 214, 118, 255);
const HIT: Color = Color::from_rgba(255, 82, 102, 255);
const SHIP_FRAME_RATE: f32 = 8.0;

pub fn draw(game: &Game, art: &Art, time: f32, gamepad_status: &str) {
    if game.phase == Phase::Victory {
        credits(game, art);
        return;
    }
    if let Some(boss) = &game.boss
        && let Some((section, _)) = boss.colossus()
    {
        colossus_interior(boss.arena_margin(), section, time);
    } else {
        background(art.background.as_ref(), game.level, time);
    }
    if matches!(
        game.phase,
        Phase::Title | Phase::Restore | Phase::SectorSelect
    ) {
        title(game, art.ship.as_ref(), time, gamepad_status);
        if game.phase == Phase::Restore {
            restore_dialogue(game);
        } else if game.phase == Phase::SectorSelect {
            sector_select(game);
        } else {
            centered(game.message, 735.0, 18, ACCENT);
        }
        return;
    }

    flight(game, art.ship.as_ref(), time);
    hud(game);

    match game.phase {
        Phase::Paused => {
            panel(270.0, 182.0);
            centered("Pausa", 313.0, 38, STEEL);
            restore_button(PAUSE_RESUME_BUTTON, "Continuar", game.selected == 0, ACCENT);
            restore_button(
                PAUSE_TITLE_BUTTON,
                "Volver al título",
                game.selected == 1,
                STEEL,
            );
        }
        Phase::Shop => shop(game, art.portrait.as_ref()),
        Phase::Dying => death_drama(game),
        Phase::Defeat => end_screen(game),
        _ => {}
    }
}

fn background(texture: Option<&Texture2D>, level: usize, time: f32) {
    clear_background(INK);
    if let Some(texture) = texture {
        draw_texture_ex(
            texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(WIDTH, HEIGHT)),
                ..Default::default()
            },
        );
        return;
    }

    let haze = if level == 1 {
        Color::from_rgba(14, 22, 38, 255)
    } else {
        Color::from_rgba(26, 19, 40, 255)
    };
    for column in 0..15 {
        let opacity = 1.0 - (column as f32 - 7.0).abs() / 8.0;
        draw_rectangle(
            column as f32 * 36.0,
            0.0,
            36.0,
            HEIGHT,
            alpha(haze, opacity),
        );
    }
    for index in 0..80 {
        let x = ((index * 197 + 31) % WIDTH as usize) as f32;
        let layer = (index % 3) as f32;
        let y = ((index * 97) as f32 + time * (16.0 + layer * 17.0)).rem_euclid(HEIGHT);
        draw_rectangle(
            x,
            y,
            1.0 + layer * 0.25,
            1.0 + layer * 1.25,
            alpha(MUTED, 0.16 + layer * 0.11),
        );
    }
    for x in [18.0, WIDTH - 18.0] {
        draw_line(x, HUD_HEIGHT, x, HEIGHT, 1.0, alpha(LINE, 0.65));
        for index in 0..14 {
            let y = HUD_HEIGHT + (index as f32 * 56.0 + time * 38.0) % (HEIGHT - HUD_HEIGHT);
            draw_line(x - 3.0, y, x + 3.0, y, 1.0, LINE);
        }
    }
}

fn title(game: &Game, ship: Option<&ShipArt>, time: f32, gamepad_status: &str) {
    let center = WIDTH / 2.0;
    for radius in [71.0, 95.0] {
        draw_circle_lines(center, 183.0, radius, 1.0, LINE);
    }
    draw_line(center - 115.0, 183.0, center - 60.0, 183.0, 1.0, LINE);
    draw_line(center + 60.0, 183.0, center + 115.0, 183.0, 1.0, LINE);
    player_ship(ship, vec2(center, 183.0), 2.6, time);
    centered("ÓRBITA", 348.0, 77, STEEL);
    centered("Diez sectores. Tres vidas.", 384.0, 24, MUTED);

    for (index, mode) in Mode::OPTIONS.into_iter().enumerate() {
        restore_button(
            mode_button(index),
            mode.label(),
            game.selected == index,
            ACCENT,
        );
    }
    let hover = TITLE_RESTORE_BUTTON.contains(mouse_position().into());
    restore_button(
        TITLE_RESTORE_BUTTON,
        "Restaurar progreso · R / Y",
        hover,
        STEEL,
    );
    centered(
        "Arriba / abajo para elegir · Intro / A para confirmar",
        609.0,
        17,
        STEEL,
    );
    centered(
        "Disparo: Espacio / RB · Propulsores: Shift / RT",
        642.0,
        18,
        STEEL,
    );
    centered("Pausa: Esc, P o Start", 669.0, 18, MUTED);
    centered(gamepad_status, 706.0, 17, MUTED);
}

fn sector_select(game: &Game) {
    panel(103.0, 507.0);
    centered("Modo libre", 151.0, 34, STEEL);
    centered(
        "Elige sector · Mejoras gratis · Sin guardar",
        180.0,
        18,
        MUTED,
    );
    for (index, stage) in STAGES.iter().enumerate() {
        restore_button(
            sector_button(index),
            &format!("{} · {}", index + 1, stage.name),
            game.selected == index,
            ACCENT,
        );
    }
    centered(
        "Intro / A para abrir el taller · Esc / Start para volver",
        583.0,
        16,
        MUTED,
    );
}

fn restore_dialogue(game: &Game) {
    panel(235.0, 272.0);
    centered("¿Restaurar progreso?", 282.0, 31, STEEL);
    centered(
        "Se borrarán las monedas, mejoras y licencias.",
        314.0,
        17,
        MUTED,
    );
    centered(
        "Volverás al sector 1 con el equipo inicial.",
        336.0,
        17,
        MUTED,
    );
    restore_button(
        RESTORE_CANCEL_BUTTON,
        "Cancelar",
        game.selected == 0,
        ACCENT,
    );
    restore_button(
        RESTORE_ACCEPT_BUTTON,
        "Restaurar progreso",
        game.selected == 1,
        HIT,
    );
    if game.message.is_empty() {
        centered(
            "Arriba / abajo · Intro / A · Esc / Start para cancelar",
            482.0,
            16,
            MUTED,
        );
    } else {
        centered(game.message, 482.0, 18, HIT);
    }
}

fn restore_button(area: Rect, label: &str, selected: bool, color: Color) {
    draw_rectangle(
        area.x,
        area.y,
        area.w,
        area.h,
        if selected { alpha(LINE, 0.65) } else { PANEL },
    );
    draw_rectangle_lines(
        area.x,
        area.y,
        area.w,
        area.h,
        1.0,
        if selected { color } else { LINE },
    );
    centered(label, area.y + area.h * 0.5 + 6.0, 19, color);
}

fn colossus_interior(margin: f32, section: usize, time: f32) {
    clear_background(INK);
    let power = [SKYBLUE, GOLD, HIT][section];
    draw_rectangle(
        margin,
        HUD_HEIGHT,
        WIDTH - 2.0 * margin,
        HEIGHT - HUD_HEIGHT,
        PANEL,
    );
    for column in 0..5 {
        let x = margin + (column as f32 + 0.5) * (WIDTH - 2.0 * margin) / 5.0;
        draw_line(x, HUD_HEIGHT, x, HEIGHT, 1.0, alpha(LINE, 0.30));
    }
    for x in [margin, WIDTH - margin] {
        let left = if x < WIDTH / 2.0 { x - margin } else { x };
        draw_rectangle(left, HUD_HEIGHT, margin, HEIGHT - HUD_HEIGHT, LINE);
        draw_line(x, HUD_HEIGHT, x, HEIGHT, 3.0, power);
        for index in 0..9 {
            let y = HUD_HEIGHT + (index as f32 * 88.0 + time * 42.0) % (HEIGHT - HUD_HEIGHT);
            draw_rectangle(left + 8.0, y, margin - 16.0, 40.0, INK);
            draw_line(
                left + 14.0,
                y + 28.0,
                left + margin - 14.0,
                y + 12.0,
                2.0,
                alpha(power, 0.6),
            );
        }
    }
}

fn flight(game: &Game, ship: Option<&ShipArt>, time: f32) {
    if let Some(boss) = &game.boss {
        if side_warning(game) {
            let width = game.stage().side_lanes as f32 * boss.side_lane_width();
            let margin = boss.arena_margin();
            let opacity = 0.09 + 0.06 * (time * 20.0).sin().abs();
            for x in [margin, WIDTH - margin - width] {
                draw_rectangle(
                    x,
                    HUD_HEIGHT,
                    width,
                    HEIGHT - HUD_HEIGHT,
                    alpha(PURPLE, opacity),
                );
            }
        }
        if let Some((origin, active)) = boss.rival_beam(game.stage())
            && (active || origin.y + 16.0 < game.player.position.y)
        {
            let (width, color) = if active {
                (15.0, HIT)
            } else {
                (3.0, alpha(HIT, 0.48))
            };
            draw_line(origin.x, origin.y, origin.x, HEIGHT, width, color);
            if active {
                draw_line(origin.x, origin.y, origin.x, HEIGHT, 4.0, WHITE);
            }
        }
    }

    for pickup in &game.pickups {
        let point = pickup.position;
        match pickup.loot {
            Loot::Credits(_) => {
                draw_poly(point.x, point.y, 4, 8.0, 0.0, GOLD);
                draw_poly(point.x, point.y, 4, 3.1, 0.0, PANEL);
            }
            loot => {
                let (mark, color) = match loot {
                    Loot::Weapon => ("A", ACCENT),
                    Loot::Shield => ("E", SKYBLUE),
                    Loot::Fuel => ("C", ORANGE),
                    // Los puntos se dibujan como un rombo en la otra rama.
                    Loot::Credits(_) => unreachable!(),
                };
                let pulse = (pickup.age * 6.0).sin() * 2.0;
                draw_circle(point.x, point.y, 15.0 + pulse, alpha(color, 0.18));
                draw_poly(point.x, point.y, 6, 12.5, 0.0, PANEL);
                draw_poly_lines(point.x, point.y, 6, 12.5, 0.0, 2.0, color);
                let width = measure_text(mark, None, 17, 1.0).width;
                draw_text(mark, point.x - width / 2.0, point.y + 6.0, 17.0, color);
            }
        }
    }

    for enemy in &game.enemies {
        let p = enemy.position;
        let r = enemy.radius;
        let hull = if enemy.flash > 0.0 { HIT } else { STEEL };
        match enemy.kind {
            EnemyKind::Debris => {
                let rotation = time * 27.0 + p.x;
                draw_poly(
                    p.x,
                    p.y,
                    7,
                    r,
                    rotation,
                    if enemy.flash > 0.0 { HIT } else { MUTED },
                );
                draw_poly(p.x, p.y, 6, r * 0.77, rotation + 6.0, LINE);
                draw_circle(p.x - r * 0.25, p.y + r * 0.13, r * 0.22, PANEL);
                continue;
            }
            EnemyKind::Drifter => {
                draw_triangle(
                    p + vec2(0.0, r),
                    p + vec2(-r, -5.0),
                    p + vec2(r, -5.0),
                    hull,
                );
                draw_circle(p.x, p.y - 2.0, 3.0, MUTED);
                continue;
            }
            EnemyKind::LifeCourier => {
                for offset in [-5.0, 5.0] {
                    draw_line(
                        p.x + offset,
                        p.y - 6.0,
                        p.x + offset,
                        p.y - 30.0,
                        2.0,
                        alpha(ACCENT, 0.52),
                    );
                }
                draw_poly(p.x, p.y, 4, r + 4.0, 0.0, GOLD);
                draw_poly(p.x, p.y, 4, r, 0.0, PANEL);
                draw_line(p.x - 6.0, p.y, p.x + 6.0, p.y, 2.5, ACCENT);
                draw_line(p.x, p.y - 6.0, p.x, p.y + 6.0, 2.5, ACCENT);
                continue;
            }
            EnemyKind::Carrier => {
                draw_poly(p.x, p.y, 6, r, 30.0, hull);
                draw_poly(p.x, p.y, 6, r - 5.0, 30.0, PANEL);
                for offset in [-16.0, 16.0] {
                    draw_rectangle(p.x + offset - 6.0, p.y - 2.0, 12.0, 23.0, PURPLE);
                    draw_rectangle(p.x + offset - 4.0, p.y + 4.0, 8.0, 15.0, INK);
                }
                continue;
            }
            EnemyKind::Battery => {
                draw_poly(p.x, p.y, 6, r, 30.0, hull);
                draw_poly(p.x, p.y, 6, r - 6.0, 30.0, PANEL);
                for offset in [-14.0, 0.0, 14.0] {
                    draw_rectangle(p.x + offset - 3.0, p.y, 6.0, 17.0, PURPLE);
                }
                continue;
            }
            EnemyKind::Volatile => {
                let warning = enemy
                    .death_timer
                    .is_some_and(|timer| (timer * 20.0) as u32 % 2 == 0);
                let color = if warning { WHITE } else { HIT };
                draw_poly(
                    p.x,
                    p.y,
                    5,
                    r,
                    18.0,
                    if enemy.death_timer.is_some() {
                        color
                    } else {
                        hull
                    },
                );
                draw_poly(p.x, p.y, 5, r * 0.73, 18.0, PANEL);
                draw_circle(p.x, p.y, r * 0.32, if warning { WHITE } else { ORANGE });
                if let Some(timer) = enemy.death_timer {
                    draw_circle_lines(p.x, p.y, r + 5.0 + (0.76 - timer) * 17.0, 2.0, ORANGE);
                }
                continue;
            }
            EnemyKind::Fragile => {
                draw_triangle(
                    p + vec2(0.0, r),
                    p + vec2(-r, -7.0),
                    p + vec2(r, -7.0),
                    hull,
                );
                draw_circle(p.x, p.y - 2.0, 2.5, SKYBLUE);
                continue;
            }
            _ => {}
        }
        if enemy.kind == EnemyKind::Rammer {
            draw_triangle(
                p + vec2(0.0, 13.0),
                p + vec2(-8.0, -6.0),
                p + vec2(8.0, -6.0),
                hull,
            );
            draw_line(p.x, p.y - 5.0, p.x, p.y + 6.0, 2.0, ORANGE);
            continue;
        }
        draw_triangle(
            p + vec2(0.0, r),
            p + vec2(-r, -r * 0.62),
            p + vec2(r, -r * 0.62),
            hull,
        );
        draw_triangle(
            p + vec2(0.0, r * 0.7),
            p + vec2(-r * 0.46, -r * 0.43),
            p + vec2(r * 0.46, -r * 0.43),
            PANEL,
        );
        draw_circle(p.x, p.y - r * 0.18, r * 0.23, PURPLE);
        if enemy.kind == EnemyKind::Armoured {
            for side in [-1.0, 1.0] {
                draw_rectangle(p.x + r * 0.65 * side - 4.0, p.y - 7.0, 8.0, 15.0, hull);
            }
        }
    }
    if let Some(boss) = &game.boss {
        boss_ship(boss, game.level);
    }

    if let Some(laser) = game.laser {
        let p = laser.origin;
        draw_line(p.x, p.y, p.x, laser.end_y, 9.0, alpha(ACCENT, 0.35));
        draw_line(p.x, p.y, p.x, laser.end_y, 3.0, WHITE);
        if laser.end_y > HUD_HEIGHT {
            draw_circle(p.x, laser.end_y, 5.0, ACCENT);
            draw_circle(p.x, laser.end_y, 2.5, WHITE);
        }
    }
    for shot in &game.shots {
        if shot.missile {
            let p = shot.position;
            draw_line(p.x, p.y, p.x, p.y + 23.0, 7.0, alpha(ORANGE, 0.62));
            draw_triangle(
                p + vec2(0.0, -8.0),
                p + vec2(-5.0, 7.0),
                p + vec2(5.0, 7.0),
                GOLD,
            );
            continue;
        }
        let trail = shot.position - shot.velocity.normalize() * 14.0;
        draw_line(
            shot.position.x,
            shot.position.y,
            trail.x,
            trail.y,
            shot.radius * 1.5,
            ACCENT,
        );
        draw_circle(shot.position.x, shot.position.y, shot.radius * 0.62, WHITE);
    }
    for bullet in &game.hostile {
        let p = bullet.position;
        if bullet.missile {
            let trail = p - bullet.velocity.normalize_or_zero() * 18.0;
            draw_line(p.x, p.y, trail.x, trail.y, 9.0, alpha(ORANGE, 0.60));
        }
        if let Some(fuse) = bullet.fuse {
            let ring = bullet.radius + 5.0 + (1.0 - fuse) * 8.0;
            draw_circle_lines(p.x, p.y, ring, 2.0, GOLD);
        }
        draw_circle(p.x, p.y, bullet.radius + 3.5, alpha(PURPLE, 0.22));
        draw_circle(p.x, p.y, bullet.radius, PURPLE);
        draw_circle(
            p.x,
            p.y,
            bullet.radius * 0.42,
            Color::from_rgba(243, 216, 255, 255),
        );
    }

    let player = &game.player;
    let blink = player.invulnerable > 0.0 && (player.invulnerable * 16.0) as u32 % 2 == 0;
    if player.respawn == 0.0 && !blink && player.lives > 0 {
        let p = player.position;
        let (flame, color) = if player.boosting {
            (36.0, ORANGE)
        } else {
            (21.0, ACCENT)
        };
        draw_triangle(
            p + vec2(-5.0, 12.0),
            p + vec2(5.0, 12.0),
            p + vec2(0.0, flame + (time * 39.0).sin() * 4.0),
            color,
        );
        player_ship(ship, p, 1.0, time);
        if player.armour {
            draw_poly_lines(p.x, p.y, 6, 24.0, 30.0, 2.0, GOLD);
        }
        if player.shield_time > 0.0 {
            draw_circle_lines(p.x, p.y, 28.0, 2.0, SKYBLUE);
        }
    }

    for burst in &game.bursts {
        let progress = burst.elapsed / 0.65;
        let p = burst.position;
        draw_circle_lines(
            p.x,
            p.y,
            burst.size * (0.25 + progress),
            2.0,
            alpha(burst.color, 1.0 - progress),
        );
        for index in 0..12 {
            let spark = burst.spark(index);
            draw_circle(
                spark.x,
                spark.y,
                3.0 * (1.0 - progress),
                alpha(burst.color, 1.0 - progress),
            );
        }
    }

    if game.phase == Phase::Salvage {
        notice(
            &format!(
                "Jefe destruido · Recoge los puntos · {:.0} s",
                game.salvage_left.ceil()
            ),
            ACCENT,
        );
    } else if game.phase == Phase::Playing && game.message_time > 0.0 {
        notice(game.message, ACCENT);
    } else if game.phase == Phase::Playing && game.level_time < 1.7 {
        notice(
            &format!("Sector {} · {}", game.level, game.stage().name),
            STEEL,
        );
    }
}

fn player_ship(art: Option<&ShipArt>, p: Vec2, scale: f32, time: f32) {
    if let Some(ship) = art {
        let frame = (time * SHIP_FRAME_RATE) as u32 % ship.frames;
        let frame_width = ship.texture.width() / ship.frames as f32;
        let source = Rect::new(
            frame as f32 * frame_width,
            0.0,
            frame_width,
            ship.texture.height(),
        );
        draw_sprite(&ship.texture, source, p, 36.0 * scale);
        return;
    }

    let nose = p + vec2(0.0, -18.0) * scale;
    let tail = p + vec2(0.0, 10.0) * scale;
    draw_triangle(nose, p + vec2(-17.0, 15.0) * scale, tail, STEEL);
    draw_triangle(nose, tail, p + vec2(17.0, 15.0) * scale, STEEL);
    draw_triangle(
        nose,
        p + vec2(-6.0, 10.0) * scale,
        p + vec2(6.0, 10.0) * scale,
        MUTED,
    );
    draw_circle(p.x, p.y - 2.0 * scale, 3.0 * scale, ACCENT);
}

fn boss_ship(boss: &Boss, level: usize) {
    let p = boss.position;
    let hull = if boss.flash > 0.0 { HIT } else { STEEL };
    if let Some((section, revealing)) = boss.serpent() {
        let positions = boss.serpent_positions();
        for pair in positions[section..].windows(2) {
            draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, 7.0, LINE);
        }
        for &position in &positions[section + 1..] {
            draw_poly_lines(position.x, position.y, 6, 27.0, 30.0, 2.0, MUTED);
        }
        let color = if revealing { MUTED } else { hull };
        draw_poly(p.x, p.y, 6, boss.radius, 30.0, color);
        draw_poly(p.x, p.y, 6, boss.radius - 6.0, 30.0, PANEL);
        draw_circle(p.x, p.y, 10.0, if revealing { LINE } else { PURPLE });
        return;
    }
    if let Some((section, revealing)) = boss.colossus() {
        for (index, &(position, _)) in COLOSSUS_PARTS.iter().enumerate() {
            if index < section {
                draw_poly_lines(position.x, position.y, 6, boss.radius, 30.0, 2.0, MUTED);
                draw_line(
                    position.x - 12.0,
                    position.y - 10.0,
                    position.x + 12.0,
                    position.y + 10.0,
                    2.0,
                    MUTED,
                );
            } else if index == section {
                let color = if revealing {
                    MUTED
                } else if boss.flash > 0.0 {
                    HIT
                } else {
                    ACCENT
                };
                draw_line(
                    boss.arena_margin(),
                    position.y,
                    WIDTH - boss.arena_margin(),
                    position.y,
                    7.0,
                    LINE,
                );
                draw_poly(position.x, position.y, 6, boss.radius, 30.0, color);
                draw_poly(position.x, position.y, 6, boss.radius - 6.0, 30.0, PANEL);
                draw_circle(position.x, position.y, 11.0, color);
            } else {
                draw_poly(position.x, position.y, 6, boss.radius, 30.0, LINE);
                draw_poly(position.x, position.y, 6, boss.radius - 5.0, 30.0, PANEL);
                for offset in [-6.0, 0.0, 6.0] {
                    draw_line(
                        position.x - 13.0,
                        position.y + offset,
                        position.x + 13.0,
                        position.y + offset,
                        2.0,
                        LINE,
                    );
                }
            }
        }
        return;
    }
    if boss.rival() {
        let nose = p + vec2(0.0, 18.0);
        let tail = p - vec2(0.0, 10.0);
        let color = if boss.flash > 0.0 { HIT } else { PURPLE };
        draw_triangle(nose, p + vec2(-17.0, -15.0), tail, hull);
        draw_triangle(nose, tail, p + vec2(17.0, -15.0), hull);
        draw_triangle(nose, p + vec2(-6.0, -10.0), p + vec2(6.0, -10.0), color);
        draw_triangle(tail, p + vec2(-4.0, -14.0), p + vec2(0.0, -25.0), ORANGE);
        draw_circle(p.x, p.y + 2.0, 3.0, PANEL);
        return;
    }
    if let Some(arms) = boss.arms() {
        for (index, hp) in arms.into_iter().enumerate() {
            if hp > 0 {
                let (arm, radius, health, flashing) = boss.arm(index);
                draw_line(p.x, p.y, arm.x, arm.y, 7.0, LINE);
                draw_poly(
                    arm.x,
                    arm.y,
                    6,
                    radius,
                    30.0,
                    if flashing { HIT } else { STEEL },
                );
                draw_poly(arm.x, arm.y, 6, radius - 5.0, 30.0, PANEL);
                for offset in [-10.0, 10.0] {
                    draw_rectangle(arm.x + offset - 3.0, arm.y, 6.0, 17.0, ORANGE);
                }
                draw_rectangle(arm.x - 24.0, arm.y - radius - 7.0, 48.0, 4.0, LINE);
                draw_rectangle(arm.x - 24.0, arm.y - radius - 7.0, 48.0 * health, 4.0, HIT);
            }
        }
    }
    let span = if level == 1 { 69.0 } else { 82.0 };
    for side in [-1.0, 1.0] {
        draw_triangle(
            p + vec2(8.0 * side, -36.0),
            p + vec2(span * side, -12.0),
            p + vec2(48.0 * side, 43.0),
            hull,
        );
        draw_triangle(
            p + vec2(27.0 * side, -15.0),
            p + vec2((span - 12.0) * side, -8.0),
            p + vec2(43.0 * side, 24.0),
            LINE,
        );
        draw_circle(p.x + 43.0 * side, p.y + 15.0, 5.0, PURPLE);
    }
    draw_poly(p.x, p.y, 6, boss.radius, 30.0, hull);
    draw_poly(p.x, p.y, 6, 32.0, 30.0, PANEL);
    draw_circle(p.x, p.y, 13.0, PURPLE);
    draw_circle(p.x, p.y, 5.0, WHITE);
    if let Some((core, radius, open)) = boss.core() {
        let color = if open { ACCENT } else { GOLD };
        draw_circle(core.x, core.y, radius, PANEL);
        draw_circle_lines(core.x, core.y, radius, 2.0, color);
        if open {
            draw_circle(
                core.x,
                core.y,
                10.0,
                if boss.flash > 0.0 { HIT } else { ACCENT },
            );
        } else {
            for y in [-7.0, 0.0, 7.0] {
                draw_line(
                    core.x - 13.0,
                    core.y + y,
                    core.x + 13.0,
                    core.y + y,
                    3.0,
                    GOLD,
                );
            }
        }
    }
}

fn side_warning(game: &Game) -> bool {
    game.boss.as_ref().is_some_and(|boss| {
        boss.next_attack(game.stage()) == Attack::Sides
            && boss.shot_delay < 0.55
            && boss.muzzle().y + 16.0 < game.player.position.y
    })
}

fn hud(game: &Game) {
    let player = &game.player;
    draw_rectangle(0.0, 0.0, WIDTH, HUD_HEIGHT, PANEL);
    draw_line(0.0, HUD_HEIGHT, WIDTH, HUD_HEIGHT, 1.0, LINE);
    draw_text(
        format!("SECTOR {}/{}", game.level, STAGES.len()),
        19.0,
        26.0,
        19.0,
        ACCENT,
    );
    draw_text(
        format!("ARMA {}/{}", player.weapon, game.profile.weapon_cap()),
        163.0,
        26.0,
        19.0,
        STEEL,
    );
    match game.mode {
        Mode::Free => {
            draw_text("LIBRE", 287.0, 26.0, 16.0, ACCENT);
        }
        Mode::Expert => {
            draw_text("EXPERTO", 287.0, 26.0, 16.0, GOLD);
        }
        Mode::Normal => (),
    }
    draw_text(format!("VIDAS {}", player.lives), 19.0, 52.0, 19.0, STEEL);
    let shield = if player.shield_time > 0.0 {
        format!("ESC {:.1}s", player.shield_time)
    } else {
        "ESC 0s".to_owned()
    };
    draw_text(
        shield,
        114.0,
        52.0,
        18.0,
        if player.shield_time > 0.0 {
            SKYBLUE
        } else {
            MUTED
        },
    );
    draw_text(
        if player.armour { "BLIND 1" } else { "BLIND 0" },
        214.0,
        52.0,
        18.0,
        if player.armour { GOLD } else { MUTED },
    );

    let points = format!("{} monedas", game.profile.credits);
    let width = measure_text(&points, None, 24, 1.0).width;
    draw_text(&points, WIDTH - width - 18.0, 28.0, 24.0, GOLD);
    draw_text("COMB.", 336.0, 52.0, 17.0, MUTED);
    draw_rectangle(397.0, 44.0, 125.0, 8.0, LINE);
    draw_rectangle(
        397.0,
        44.0,
        125.0 * player.fuel / game.profile.max_fuel(),
        8.0,
        if player.boosting { GOLD } else { ORANGE },
    );

    if let Some(boss) = &game.boss {
        centered(game.stage().boss_name, 86.0, 17, STEEL);
        draw_rectangle(105.0, 93.0, 330.0, 4.0, LINE);
        draw_rectangle(105.0, 93.0, 330.0 * boss.health_fraction(), 4.0, HIT);
        if side_warning(game) {
            centered("CIERRE LATERAL", 116.0, 19, PURPLE);
        } else if let Some((_, _, open)) = boss.core() {
            centered(
                if open {
                    "NÚCLEO EXPUESTO"
                } else {
                    "NÚCLEO BLINDADO"
                },
                116.0,
                18,
                if open { ACCENT } else { GOLD },
            );
        } else if let Some(arms) = boss.arms() {
            centered(
                if arms == [0, 0] {
                    "FASE 2 · CABEZA"
                } else {
                    "FASE 1 · DESTRUYE LOS BRAZOS"
                },
                116.0,
                17,
                STEEL,
            );
        } else if let Some((section, _)) = boss.serpent() {
            centered(
                &format!("SECCIÓN {}/{}", section + 1, boss.serpent_positions().len()),
                116.0,
                17,
                STEEL,
            );
        } else if let Some((section, revealing)) = boss.colossus() {
            let label = if revealing && section == 0 {
                "ENTRANDO EN EL CASCO".to_owned()
            } else {
                format!(
                    "FASE {}/{} · {}",
                    section + 1,
                    COLOSSUS_PARTS.len(),
                    COLOSSUS_PARTS[section].1
                )
            };
            centered(&label, 116.0, 17, ACCENT);
        } else if boss
            .rival_beam(game.stage())
            .is_some_and(|(_, active)| !active)
        {
            centered("LÁSER EN CARGA", 116.0, 17, HIT);
        }
    }
}

fn shop(game: &Game, portrait: Option<&Texture2D>) {
    panel(137.0, 574.0);
    let free = game.mode == Mode::Free;
    if let Some(portrait) = portrait {
        let line = if game.selected == ShopUpgrade::ITEMS.len() {
            "Cuando quieras, al siguiente sector."
        } else if free {
            "Puedes probar el equipo sin gastar monedas."
        } else {
            "Puedes gastar aquí las monedas que recogiste."
        };
        draw_dialogue(portrait, "Mecánica", line);
    }
    centered("Taller orbital", 184.0, 38, STEEL);
    let balance = if free {
        "Modo libre · Mejoras gratis".to_owned()
    } else {
        format!("Saldo: {} monedas", game.profile.credits)
    };
    centered(&balance, 218.0, 23, GOLD);
    let rows_top = 233.0;
    let row_step = 46.0;
    for (index, upgrade) in ShopUpgrade::ITEMS.into_iter().enumerate() {
        let y = rows_top + index as f32 * row_step;
        let selected = game.selected == index;
        menu_row(y, selected);
        let (mark, color) = match upgrade {
            ShopUpgrade::Cadence => ("C", ACCENT),
            ShopUpgrade::Handling => ("M", GREEN),
            ShopUpgrade::Armour => ("B", GOLD),
            ShopUpgrade::Cannons => ("A", PURPLE),
            ShopUpgrade::Tank => ("D", ORANGE),
            ShopUpgrade::Magnet => ("I", SKYBLUE),
            ShopUpgrade::WeaponLicense => ("L", ACCENT),
            ShopUpgrade::Refuel => ("R", ORANGE),
        };
        draw_text(mark, 61.0, y + 29.0, 24.0, color);
        let cap = game.profile.weapon_cap();
        let weapon_picker = free && matches!(upgrade, ShopUpgrade::WeaponLicense);
        let label = match upgrade.rank(&game.profile) {
            Some(rank) => format!("{} · {rank}/{MAX_RANK}", upgrade.label()),
            None if weapon_picker => format!("Arma de vuelo · {}/{MAX_WEAPON}", game.player.weapon),
            None if matches!(upgrade, ShopUpgrade::WeaponLicense) => {
                format!("{} · {cap}/{MAX_WEAPON}", upgrade.label())
            }
            None => upgrade.label().to_owned(),
        };
        draw_text(label, 85.0, y + 22.0, 22.0, STEEL);
        let description = if weapon_picker {
            game.player
                .weapon
                .checked_sub(1)
                .map_or("Disparo básico", |index| WEAPON_NAMES[usize::from(index)])
                .to_owned()
        } else if free && matches!(upgrade, ShopUpgrade::Refuel) {
            "Recarga hasta media barra".to_owned()
        } else if matches!(upgrade, ShopUpgrade::WeaponLicense) && cap < MAX_WEAPON {
            format!(
                "Sig. {} · {} · Recógelo en vuelo",
                cap + 1,
                WEAPON_NAMES[usize::from(cap)]
            )
        } else {
            upgrade.description().to_owned()
        };
        draw_text(description, 85.0, y + 41.0, 16.0, MUTED);
        let unavailable = if weapon_picker {
            None
        } else {
            upgrade.unavailable(&game.profile, &game.player, game.refuel_used)
        };
        let price = unavailable.map_or_else(
            || {
                if free {
                    "Gratis".to_owned()
                } else {
                    format!("{} m", upgrade.price(&game.profile))
                }
            },
            str::to_owned,
        );
        let width = measure_text(&price, None, 18, 1.0).width;
        draw_text(
            &price,
            476.0 - width,
            y + 26.0,
            18.0,
            if unavailable.is_some() { MUTED } else { GOLD },
        );
    }
    let selected = game.selected == ShopUpgrade::ITEMS.len();
    let launch_y = rows_top + ShopUpgrade::ITEMS.len() as f32 * row_step;
    menu_row(launch_y, selected);
    centered(
        &format!("Despegar al sector {}", game.shop_next_level),
        launch_y + 31.0,
        24,
        if selected { ACCENT } else { STEEL },
    );

    centered(game.message, launch_y + 66.0, 19, ACCENT);
    centered(
        "Arriba / abajo para elegir · Intro / A para aceptar",
        launch_y + 94.0,
        17,
        MUTED,
    );
}

// Punto de partida para dibujar un personaje hablando, sin cambiar las reglas del taller.
fn draw_dialogue(portrait: &Texture2D, speaker: &str, line: &str) {
    draw_rectangle(33.0, 77.0, WIDTH - 66.0, 50.0, PANEL);
    draw_rectangle_lines(33.0, 77.0, WIDTH - 66.0, 50.0, 1.0, LINE);
    let source = Rect::new(0.0, 0.0, portrait.width(), portrait.height());
    draw_sprite(portrait, source, vec2(59.0, 102.0), 40.0);
    draw_text(speaker, 88.0, 98.0, 19.0, ACCENT);
    draw_text(line, 88.0, 117.0, 17.0, STEEL);
}

fn draw_sprite(texture: &Texture2D, source: Rect, center: Vec2, max_size: f32) {
    let size = vec2(source.w, source.h) * (max_size / source.w.max(source.h));
    let position = center - size / 2.0;
    draw_texture_ex(
        texture,
        position.x,
        position.y,
        WHITE,
        DrawTextureParams {
            source: Some(source),
            dest_size: Some(size),
            ..Default::default()
        },
    );
}

fn death_drama(game: &Game) {
    let elapsed = DEATH_DRAMA_TIME - game.death_left;
    let p = game.player.position;
    let pulse = (1.0 - elapsed / 1.65).max(0.0);
    draw_circle_lines(
        p.x,
        p.y,
        37.0 + elapsed * 155.0,
        3.0,
        alpha(HIT, pulse * 0.62),
    );
    let fade = ((elapsed - 0.38) / (DEATH_DRAMA_TIME - 0.38)).clamp(0.0, 1.0);
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, alpha(INK, fade * 0.86));
}

fn credits(game: &Game, art: &Art) {
    let time = game.credits_time;
    background(art.background.as_ref(), game.level, time);
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, alpha(INK, 0.37));
    centered("Misión cumplida", 94.0, 45, STEEL);
    centered(game.mode.label(), 128.0, 21, ACCENT);

    let p = vec2(
        WIDTH / 2.0 + (time * 0.74).sin() * 135.0,
        224.0 + (time * 1.09).sin() * 47.0,
    );
    for index in 0..15 {
        let x = ((index * 137 + 19) % WIDTH as usize) as f32;
        let y = 151.0 + (index as f32 * 23.0 + time * 48.0).rem_euclid(158.0);
        draw_line(x, y, x, y + 9.0, 1.0, alpha(ACCENT, 0.28));
    }
    let flame = 39.0 + (time * 28.0).sin() * 8.0;
    draw_triangle(
        p + vec2(-7.0, 12.0),
        p + vec2(7.0, 12.0),
        p + vec2(0.0, flame),
        alpha(ACCENT, 0.65),
    );
    player_ship(art.ship.as_ref(), p, 1.65, time);

    let stats = &game.stats;
    let seconds = stats.elapsed as u64;
    let rows = [
        ("Enemigos derrotados", stats.enemies.to_string()),
        ("Jefes derrotados", stats.bosses.to_string()),
        ("Monedas conseguidas", stats.coins.to_string()),
        (
            if game.mode == Mode::Free {
                "Mejoras instaladas"
            } else {
                "Mejoras compradas"
            },
            stats.upgrades.to_string(),
        ),
        ("Vidas perdidas", stats.lives_lost.to_string()),
        (
            "Tiempo del intento",
            format!(
                "{:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            ),
        ),
    ];
    let top = (676.0 - time * 36.0).max(369.0);
    for (index, (label, value)) in rows.into_iter().enumerate() {
        let y = top + index as f32 * 34.0;
        let opacity = ((675.0 - y) / 55.0).clamp(0.0, 1.0);
        if opacity == 0.0 {
            continue;
        }
        draw_text(label, 64.0, y, 22.0, alpha(STEEL, opacity));
        let width = measure_text(&value, None, 22, 1.0).width;
        draw_text(&value, WIDTH - 64.0 - width, y, 22.0, alpha(GOLD, opacity));
        draw_line(
            64.0,
            y + 8.0,
            WIDTH - 64.0,
            y + 8.0,
            1.0,
            alpha(LINE, opacity),
        );
    }
    let credit_opacity = ((time - 9.0) / 2.0).clamp(0.0, 1.0);
    centered(
        "Un proyecto de cblemke · Rust y Macroquad",
        615.0,
        18,
        alpha(STEEL, credit_opacity),
    );
    centered(
        "Música de cierre: The Final Credits",
        642.0,
        16,
        alpha(MUTED, credit_opacity),
    );
    if time >= CREDITS_MIN_TIME {
        centered(
            "Intro / A o Esc / Start para volver al título",
            723.0,
            17,
            MUTED,
        );
    }
}

fn end_screen(game: &Game) {
    panel(286.0, 193.0);
    centered("Fin de la partida", 345.0, 40, HIT);
    centered(
        &format!("Monedas recogidas: {}", game.stats.coins),
        393.0,
        23,
        STEEL,
    );
    let next = if game.mode == Mode::Free {
        "Intro / A para elegir sector"
    } else {
        "Intro / A para abrir el taller"
    };
    centered(next, 431.0, 21, MUTED);
    centered("Esc / Start para volver al título", 457.0, 17, MUTED);
}

fn panel(y: f32, height: f32) {
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, alpha(INK, 0.73));
    draw_rectangle(33.0, y, WIDTH - 66.0, height, PANEL);
    draw_rectangle_lines(33.0, y, WIDTH - 66.0, height, 1.0, LINE);
    draw_rectangle(33.0, y, WIDTH - 66.0, 2.0, ACCENT);
}

fn menu_row(y: f32, selected: bool) {
    let color = if selected { ACCENT } else { LINE };
    draw_rectangle(
        49.0,
        y,
        WIDTH - 98.0,
        45.0,
        alpha(LINE, if selected { 0.52 } else { 0.17 }),
    );
    draw_rectangle_lines(49.0, y, WIDTH - 98.0, 45.0, 1.0, color);
}

fn notice(text: &str, color: Color) {
    draw_rectangle(67.0, HEIGHT - 67.0, WIDTH - 134.0, 37.0, alpha(PANEL, 0.93));
    centered(text, HEIGHT - 42.0, 20, color);
}

fn centered(text: &str, y: f32, size: u16, color: Color) {
    let width = measure_text(text, None, size, 1.0).width;
    draw_text(text, (WIDTH - width) / 2.0, y, f32::from(size), color);
}

fn alpha(color: Color, opacity: f32) -> Color {
    Color {
        a: opacity,
        ..color
    }
}
