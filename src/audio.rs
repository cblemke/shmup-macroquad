use std::f32::consts::TAU;
use std::io::Cursor;
use std::num::NonZero;

#[cfg(target_os = "linux")]
use cpal as _;
use rodio::buffer::SamplesBuffer;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use crate::game::{Game, Phase};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Flight,
    Boss,
    Fanfare,
    Credits,
}

impl Theme {
    fn for_game(game: &Game) -> Option<Self> {
        match game.phase {
            Phase::Playing if game.boss.is_some() => Some(Self::Boss),
            Phase::Playing => Some(Self::Flight),
            Phase::Salvage => Some(Self::Fanfare),
            Phase::Shop if game.shop_next_level > game.level => Some(Self::Fanfare),
            Phase::Victory => Some(Self::Credits),
            _ => None,
        }
    }

    fn one_shot(self) -> Option<&'static [u8]> {
        match self {
            Self::Fanfare => Some(include_bytes!("sound/LevelComplete.ogg")),
            Self::Credits => Some(include_bytes!("sound/The Final Credits.ogg")),
            _ => None,
        }
    }
}

fn decode_ogg(
    bytes: &'static [u8],
) -> Result<Decoder<Cursor<&'static [u8]>>, rodio::decoder::DecoderError> {
    Decoder::builder()
        .with_data(Cursor::new(bytes))
        .with_hint("ogg")
        .with_gapless(true)
        .build()
}

struct Track {
    intro: SamplesBuffer,
    loop_part: SamplesBuffer,
}

impl Track {
    fn decode(
        intro: &'static [u8],
        loop_part: &'static [u8],
    ) -> Result<Self, rodio::decoder::DecoderError> {
        fn clip(bytes: &'static [u8]) -> Result<SamplesBuffer, rodio::decoder::DecoderError> {
            let source = decode_ogg(bytes)?;
            Ok(SamplesBuffer::new(
                source.channels(),
                source.sample_rate(),
                source.collect::<Vec<_>>(),
            ))
        }
        Ok(Self {
            intro: clip(intro)?,
            loop_part: clip(loop_part)?,
        })
    }

    fn flight() -> Result<Self, rodio::decoder::DecoderError> {
        Self::decode(
            include_bytes!("sound/Warp to the Unknown Intro.ogg"),
            include_bytes!("sound/Warp to the Unknown Loop.ogg"),
        )
    }

    fn boss() -> Result<Self, rodio::decoder::DecoderError> {
        Self::decode(
            include_bytes!("sound/BossFightIntro.ogg"),
            include_bytes!("sound/BossFightLoop.ogg"),
        )
    }
}

pub struct Audio {
    stream: MixerDeviceSink,
    music: Option<(Theme, Player)>,
    flight: Option<Track>,
    boss: Option<Track>,
    shot: SamplesBuffer,
    explosion: SamplesBuffer,
}

impl Audio {
    pub fn new() -> Result<Self, rodio::DeviceSinkError> {
        let mut stream = DeviceSinkBuilder::open_default_sink()?;
        stream.log_on_drop(false);
        Ok(Self {
            stream,
            music: None,
            flight: Track::flight()
                .inspect_err(|error| eprintln!("Música de vuelo: {error}"))
                .ok(),
            boss: Track::boss()
                .inspect_err(|error| eprintln!("Música de jefe: {error}"))
                .ok(),
            shot: effect(0.10, |t| {
                (TAU * (1120.0 * t - 3650.0 * t * t)).sin() * (1.0 - t / 0.10).powi(3)
            }),
            explosion: explosion(),
        })
    }

    pub fn update(&mut self, game: &Game) {
        if game.audio.shot {
            self.stream.mixer().add(self.shot.clone().amplify(0.14));
        }
        if game.audio.explosion {
            self.stream
                .mixer()
                .add(self.explosion.clone().amplify(0.33));
        }
        if game.phase == Phase::Paused {
            if let Some((_, sink)) = &self.music {
                sink.pause();
            }
            return;
        }

        let Some(theme) = Theme::for_game(game) else {
            self.music = None;
            return;
        };
        if let Some((current, sink)) = &self.music
            && *current == theme
        {
            sink.play();
            return;
        }

        self.music = None;
        let track = match theme {
            Theme::Flight => &self.flight,
            Theme::Boss => &self.boss,
            _ => &None,
        };
        let sink = Player::connect_new(self.stream.mixer());
        sink.pause();
        sink.set_volume(0.38);
        if let Some(track) = track {
            // Las dos partes se encolan juntas: no hay un temporizador entre la intro y el bucle.
            sink.append(track.intro.clone());
            sink.append(track.loop_part.clone().repeat_infinite());
        } else if let Some(bytes) = theme.one_shot() {
            match decode_ogg(bytes) {
                Ok(source) => sink.append(source),
                Err(error) => eprintln!("Música de {theme:?}: {error}"),
            }
        }
        sink.play();
        self.music = Some((theme, sink));
    }
}

fn effect(duration: f32, mut sample: impl FnMut(f32) -> f32) -> SamplesBuffer {
    const RATE: u32 = 48_000;
    let frames = (duration * RATE as f32) as usize;
    let samples = (0..frames)
        .map(|frame| sample(frame as f32 / RATE as f32).clamp(-1.0, 1.0))
        .collect::<Vec<_>>();
    SamplesBuffer::new(
        NonZero::new(1).unwrap(),
        NonZero::new(RATE).unwrap(),
        samples,
    )
}

fn explosion() -> SamplesBuffer {
    let mut random = 31_u32;
    let mut rumble = 0.0;
    effect(0.42, |t| {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = (random >> 8) as f32 / 8_388_608.0 - 1.0;
        rumble += (noise - rumble) * 0.14;
        let thump = (TAU * (105.0 * t - 72.0 * t * t)).sin();
        (rumble * 1.5 + noise * 0.24 * (-t * 18.0).exp() + thump * 0.35) * (-t * 9.0).exp()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::Profile;
    use std::time::Duration;

    #[test]
    fn supplied_intros_and_loops_decode_at_matching_rates() {
        for track in [Track::flight().unwrap(), Track::boss().unwrap()] {
            assert_eq!(track.intro.sample_rate(), track.loop_part.sample_rate());
            assert_eq!(track.intro.channels(), track.loop_part.channels());
            assert!(track.intro.total_duration().unwrap() > Duration::ZERO);
            assert!(track.loop_part.total_duration().unwrap() > Duration::ZERO);
        }
    }

    #[test]
    fn fanfare_survives_the_workshop_transition_but_not_the_next_launch() {
        let mut game = Game::new(Profile::default());
        game.phase = Phase::Shop;
        assert_eq!(Theme::for_game(&game), None);
        game.phase = Phase::Salvage;
        assert_eq!(Theme::for_game(&game), Some(Theme::Fanfare));
        game.phase = Phase::Shop;
        game.shop_next_level = 2;
        assert_eq!(Theme::for_game(&game), Some(Theme::Fanfare));
        game.phase = Phase::Playing;
        game.level = 2;
        assert_eq!(Theme::for_game(&game), Some(Theme::Flight));
        game.phase = Phase::Dying;
        assert_eq!(Theme::for_game(&game), None);
        game.phase = Phase::Victory;
        assert_eq!(Theme::for_game(&game), Some(Theme::Credits));
    }

    #[test]
    fn the_supplied_one_shots_decode_at_their_expected_lengths() {
        for (theme, range) in [(Theme::Fanfare, 9.0..12.0), (Theme::Credits, 110.0..125.0)] {
            let source = decode_ogg(theme.one_shot().unwrap()).unwrap();
            let samples_per_second =
                source.sample_rate().get() * u32::from(source.channels().get());
            assert!(range.contains(&(source.count() as f32 / samples_per_second as f32)));
        }
    }
}
