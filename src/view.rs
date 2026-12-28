use macroquad::prelude::*;

use crate::art::{Art, ShipArt};
use crate::game::{Boss, Game, HEIGHT, HUD_HEIGHT, Loot, Phase, Upgrade, WIDTH};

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
    background(art.background.as_ref(), game.level, time);
    if game.phase == Phase::Title {
        title(art.ship.as_ref(), time, gamepad_status);
        return;
    }

    flight(game, art.ship.as_ref(), time);
    hud(game);

    match game.phase {
        Phase::Paused => {
            panel(283.0, 157.0);
            centered("Pausa", 347.0, 42, STEEL);
            centered("Intro / A para continuar", 395.0, 21, MUTED);
        }
        Phase::Shop => shop(game, art.portrait.as_ref()),
        Phase::Defeat => end_screen(game, "Fin de la partida", HIT),
        Phase::Victory => end_screen(game, "Misión cumplida", ACCENT),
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

fn title(ship: Option<&ShipArt>, time: f32, gamepad_status: &str) {
    let center = WIDTH / 2.0;
    for radius in [71.0, 95.0] {
        draw_circle_lines(center, 228.0, radius, 1.0, LINE);
    }
    draw_line(center - 115.0, 228.0, center - 60.0, 228.0, 1.0, LINE);
    draw_line(center + 60.0, 228.0, center + 115.0, 228.0, 1.0, LINE);
    player_ship(ship, vec2(center, 228.0), 2.6, time);
    centered("ÓRBITA", 389.0, 77, STEEL);
    centered("Dos sectores. Tres vidas.", 433.0, 24, MUTED);

    draw_rectangle(center - 161.0, 484.0, 322.0, 46.0, PANEL);
    draw_rectangle_lines(center - 161.0, 484.0, 322.0, 46.0, 1.0, ACCENT);
    centered("Intro / A  ·  Despegar", 514.0, 25, ACCENT);
    centered("Mover: WASD, flechas, stick o cruceta", 584.0, 19, STEEL);
    centered("Disparar: Espacio, A, RB o RT", 613.0, 19, STEEL);
    centered("Pausa: Esc, P o Start", 642.0, 19, MUTED);
    centered(gamepad_status, 704.0, 17, MUTED);
}

fn flight(game: &Game, ship: Option<&ShipArt>, time: f32) {
    for pickup in &game.pickups {
        let point = pickup.position;
        match pickup.loot {
            Loot::Credits(_) => {
                draw_poly(point.x, point.y, 4, 8.0, 0.0, GOLD);
                draw_poly(point.x, point.y, 4, 3.1, 0.0, PANEL);
            }
            Loot::Upgrade(upgrade) => {
                let (mark, color) = upgrade_marker(upgrade);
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
        if enemy.armoured {
            for side in [-1.0, 1.0] {
                draw_rectangle(p.x + r * 0.65 * side - 4.0, p.y - 7.0, 8.0, 15.0, hull);
            }
        }
    }
    if let Some(boss) = &game.boss {
        boss_ship(boss, game.level);
    }

    for shot in &game.shots {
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
        draw_triangle(
            p + vec2(-5.0, 12.0),
            p + vec2(5.0, 12.0),
            p + vec2(0.0, 21.0 + (time * 39.0).sin() * 4.0),
            ACCENT,
        );
        player_ship(ship, p, 1.0, time);
        for layer in 0..player.shields {
            draw_circle_lines(p.x, p.y, 23.0 + f32::from(layer) * 4.0, 1.5, SKYBLUE);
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
    } else if game.message_time > 0.0 {
        notice(game.message, ACCENT);
    } else if game.level_time < 1.7 {
        notice(
            if game.level == 1 {
                "Sector 1 · Umbral"
            } else {
                "Sector 2 · Núcleo"
            },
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
}

fn hud(game: &Game) {
    draw_rectangle(0.0, 0.0, WIDTH, HUD_HEIGHT, PANEL);
    draw_line(0.0, HUD_HEIGHT, WIDTH, HUD_HEIGHT, 1.0, LINE);
    draw_text(format!("SECTOR {}/2", game.level), 19.0, 26.0, 19.0, ACCENT);
    draw_text(
        format!("VIDAS {}", game.player.lives),
        19.0,
        52.0,
        19.0,
        STEEL,
    );
    draw_text(
        format!("ESCUDO {}", game.player.shields),
        123.0,
        52.0,
        19.0,
        SKYBLUE,
    );
    let points = format!("{} puntos", game.credits);
    let width = measure_text(&points, None, 24, 1.0).width;
    draw_text(&points, WIDTH - width - 18.0, 28.0, 24.0, GOLD);

    let active = Upgrade::SHOP[..3]
        .iter()
        .filter(|&&upgrade| game.player.has_upgrade(upgrade))
        .count();
    let upgrades = format!("ARMAS {active}/3");
    let width = measure_text(&upgrades, None, 19, 1.0).width;
    draw_text(&upgrades, WIDTH - width - 18.0, 52.0, 19.0, MUTED);

    if let Some(boss) = &game.boss {
        let name = if game.level == 1 {
            "CENTINELA"
        } else {
            "BASTIÓN"
        };
        centered(name, 86.0, 17, STEEL);
        draw_rectangle(105.0, 93.0, 330.0, 4.0, LINE);
        draw_rectangle(
            105.0,
            93.0,
            330.0 * f32::from(boss.hp) / f32::from(boss.max_hp),
            4.0,
            HIT,
        );
    }
}

fn shop(game: &Game, portrait: Option<&Texture2D>) {
    panel(137.0, 486.0);
    if let Some(portrait) = portrait {
        let line = if game.selected == Upgrade::SHOP.len() {
            "Cuando quieras, al segundo sector."
        } else {
            "Puedes gastar aquí los puntos que recogiste."
        };
        draw_dialogue(portrait, "Mecánica", line);
    }
    centered("Taller orbital", 193.0, 41, STEEL);
    centered(&format!("Saldo: {} puntos", game.credits), 229.0, 24, GOLD);
    for (index, upgrade) in Upgrade::SHOP.into_iter().enumerate() {
        let y = 247.0 + index as f32 * 58.0;
        let selected = game.selected == index;
        menu_row(y, selected);
        let (mark, color) = upgrade_marker(upgrade);
        draw_text(mark, 61.0, y + 29.0, 24.0, color);
        draw_text(upgrade.label(), 85.0, y + 22.0, 23.0, STEEL);
        draw_text(upgrade.description(), 85.0, y + 42.0, 17.0, MUTED);
        let price = if game.player.has_upgrade(upgrade) {
            "Máx.".to_owned()
        } else {
            format!("{} pt", upgrade.price())
        };
        let width = measure_text(&price, None, 20, 1.0).width;
        draw_text(&price, 476.0 - width, y + 26.0, 20.0, GOLD);
    }
    let selected = game.selected == Upgrade::SHOP.len();
    menu_row(479.0, selected);
    centered(
        "Despegar al sector 2",
        510.0,
        24,
        if selected { ACCENT } else { STEEL },
    );

    centered(game.message, 560.0, 19, ACCENT);
    centered(
        "Arriba / abajo para elegir · Intro / A para aceptar",
        595.0,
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

fn end_screen(game: &Game, title: &str, color: Color) {
    panel(286.0, 193.0);
    centered(title, 345.0, 40, color);
    centered(
        &format!("Puntos recogidos: {}", game.collected),
        393.0,
        23,
        STEEL,
    );
    centered("Intro / A para volver a jugar", 440.0, 21, MUTED);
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
        49.0,
        alpha(LINE, if selected { 0.52 } else { 0.17 }),
    );
    draw_rectangle_lines(49.0, y, WIDTH - 98.0, 49.0, 1.0, color);
}

fn notice(text: &str, color: Color) {
    draw_rectangle(67.0, HEIGHT - 67.0, WIDTH - 134.0, 37.0, alpha(PANEL, 0.93));
    centered(text, HEIGHT - 42.0, 20, color);
}

fn centered(text: &str, y: f32, size: u16, color: Color) {
    let width = measure_text(text, None, size, 1.0).width;
    draw_text(text, (WIDTH - width) / 2.0, y, f32::from(size), color);
}

fn upgrade_marker(upgrade: Upgrade) -> (&'static str, Color) {
    match upgrade {
        Upgrade::Cadence => ("C", ACCENT),
        Upgrade::Twin => ("D", GREEN),
        Upgrade::Spread => ("A", ORANGE),
        Upgrade::Shield => ("E", SKYBLUE),
    }
}

fn alpha(color: Color, opacity: f32) -> Color {
    Color {
        a: opacity,
        ..color
    }
}
