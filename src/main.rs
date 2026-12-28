#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod art;
mod game;
mod input;
mod view;

use macroquad::prelude::*;

use art::Art;
use game::{Game, HEIGHT, WIDTH};
use input::Controls;

fn window() -> Conf {
    Conf {
        window_title: "Órbita | Shmup".into(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        window_resizable: false,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    let art = Art::load().await;
    let mut game = Game::new();
    let mut controls = Controls::new();

    loop {
        let input = controls.read();
        let dt = get_frame_time().min(1.0 / 30.0);
        game.update(input, dt);

        view::draw(&game, &art, get_time() as f32, controls.gamepad_status());
        next_frame().await;
    }
}
