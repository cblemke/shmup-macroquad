use gilrs::{Axis, Button, EventType, Gilrs};
use macroquad::prelude::*;

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub movement: Vec2,
    pub fire: bool,
    pub boost: bool,
    pub confirm: bool,
    pub menu: bool,
    pub navigate: i32,
    pub restore: bool,
    pub click: Option<Vec2>,
}

pub struct Controls {
    pads: Option<Gilrs>,
    running_in_wsl: bool,
    previous_pad_navigation: i32,
}

impl Controls {
    pub fn new() -> Self {
        let pads = match Gilrs::new() {
            Ok(pads) => Some(pads),
            Err(error) => {
                eprintln!("Mando no disponible: {error}");
                None
            }
        };
        Self {
            pads,
            running_in_wsl: cfg!(target_os = "linux")
                && std::env::var_os("WSL_DISTRO_NAME").is_some(),
            previous_pad_navigation: 0,
        }
    }

    pub fn gamepad_status(&self) -> &'static str {
        if self
            .pads
            .as_ref()
            .is_some_and(|pads| pads.gamepads().next().is_some())
        {
            "Mando conectado"
        } else if self.running_in_wsl {
            "WSL no detecta el mando · Prueba la versión de Windows"
        } else if self.pads.is_none() {
            "No se pudo iniciar el mando · Teclado disponible"
        } else {
            "Sin mando conectado · Teclado disponible"
        }
    }

    pub fn read(&mut self) -> Input {
        let mut input = Input {
            movement: vec2(
                direction(
                    key_down(KeyCode::Left, KeyCode::A),
                    key_down(KeyCode::Right, KeyCode::D),
                ),
                direction(
                    key_down(KeyCode::Up, KeyCode::W),
                    key_down(KeyCode::Down, KeyCode::S),
                ),
            ),
            fire: is_key_down(KeyCode::Space),
            boost: key_down(KeyCode::LeftShift, KeyCode::RightShift),
            confirm: key_pressed(KeyCode::Enter, KeyCode::Space),
            menu: key_pressed(KeyCode::Escape, KeyCode::P),
            restore: is_key_pressed(KeyCode::R),
            click: is_mouse_button_pressed(MouseButton::Left).then(|| mouse_position().into()),
            navigate: direction(
                key_pressed(KeyCode::Up, KeyCode::W),
                key_pressed(KeyCode::Down, KeyCode::S),
            ) as i32,
        };

        let mut pad_navigation = 0;
        if let Some(pads) = &mut self.pads {
            while let Some(event) = pads.next_event() {
                match event.event {
                    EventType::ButtonPressed(Button::South, _) => input.confirm = true,
                    EventType::ButtonPressed(Button::North, _) => input.restore = true,
                    EventType::ButtonPressed(Button::Start, _) => input.menu = true,
                    _ => {}
                }
            }

            for (_, pad) in pads.gamepads() {
                let stick = vec2(pad.value(Axis::LeftStickX), -pad.value(Axis::LeftStickY));
                let dpad = vec2(
                    direction(
                        pad.is_pressed(Button::DPadLeft),
                        pad.is_pressed(Button::DPadRight),
                    ),
                    direction(
                        pad.is_pressed(Button::DPadUp),
                        pad.is_pressed(Button::DPadDown),
                    ),
                );
                let movement = if dpad != Vec2::ZERO { dpad } else { stick };
                if movement.length_squared() > 0.2 * 0.2 {
                    input.movement += movement;
                }
                input.fire |= pad.is_pressed(Button::South) || pad.is_pressed(Button::RightTrigger);
                input.boost |= pad.is_pressed(Button::RightTrigger2)
                    || pad
                        .button_data(Button::RightTrigger2)
                        .is_some_and(|trigger| trigger.value() > 0.4);
                if movement.y.abs() >= 0.55 {
                    pad_navigation = movement.y.signum() as i32;
                }
            }
        }

        if input.navigate == 0 && pad_navigation != self.previous_pad_navigation {
            input.navigate = pad_navigation;
        }
        self.previous_pad_navigation = pad_navigation;
        input.movement = input.movement.clamp_length_max(1.0);
        input
    }
}

fn direction(negative: bool, positive: bool) -> f32 {
    f32::from(u8::from(positive)) - f32::from(u8::from(negative))
}

fn key_down(a: KeyCode, b: KeyCode) -> bool {
    is_key_down(a) || is_key_down(b)
}

fn key_pressed(a: KeyCode, b: KeyCode) -> bool {
    is_key_pressed(a) || is_key_pressed(b)
}
