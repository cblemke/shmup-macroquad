#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod art;
mod audio;
mod boss;
mod equipment;
mod game;
mod input;
mod profile;
mod stage;
mod view;

use macroquad::prelude::*;

use art::Art;
use audio::Audio;
use game::{Game, HEIGHT, WIDTH};
use input::Controls;
use profile::Profile;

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
    if let Ok(now) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        rand::srand(now.as_nanos() as u64);
    }
    let art = Art::load().await;
    let mut audio = Audio::new()
        .inspect_err(|error| eprintln!("Audio no disponible: {error}"))
        .ok();
    let mut save_path = Profile::path();
    let mut saved_profile = match save_path.as_deref().map(Profile::load).transpose() {
        Ok(profile) => profile.unwrap_or_default(),
        Err(error) => {
            eprintln!("No se pudo leer el progreso; no se sobrescribirá: {error}");
            save_path = None;
            Profile::default()
        }
    };
    let mut game = Game::new(saved_profile);
    let mut controls = Controls::new();
    let mut retry_save_at = 0.0;

    loop {
        let input = controls.read();
        let dt = get_frame_time().min(1.0 / 30.0);
        let now = get_time();
        game.update(input, dt);
        if game.restore_requested {
            let empty = Profile::default();
            let saved = save_path.as_deref().is_some_and(|path| {
                empty
                    .save(path)
                    .inspect_err(|error| eprintln!("No se pudo restaurar: {error}"))
                    .is_ok()
            });
            game.finish_restore(saved);
            if saved {
                saved_profile = empty;
                retry_save_at = 0.0;
            }
        }
        let profile_to_save = game.profile_to_save();
        if profile_to_save != saved_profile
            && now >= retry_save_at
            && let Some(path) = &save_path
        {
            match profile_to_save.save(path) {
                Ok(()) => saved_profile = profile_to_save,
                Err(error) => {
                    eprintln!("No se pudo guardar el progreso: {error}");
                    retry_save_at = now + 2.0;
                }
            }
        }
        if let Some(audio) = &mut audio {
            audio.update(&game);
        }

        view::draw(&game, &art, now as f32, controls.gamepad_status());
        next_frame().await;
    }
}
