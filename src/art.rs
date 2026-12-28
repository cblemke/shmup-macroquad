use std::io::ErrorKind;

use macroquad::prelude::*;

// Cambia estos nombres si tus archivos tienen otras rutas.
const BACKGROUND: &str = "assets/fondo.png";
const SHIP: &str = "assets/nave.png";
const SHIP_SHEET: &str = "assets/nave-animada.png";
const PORTRAIT: &str = "assets/retrato.png";
const SHIP_FRAMES: u32 = 4;

pub struct Art {
    pub background: Option<Texture2D>,
    pub ship: Option<ShipArt>,
    pub portrait: Option<Texture2D>,
}

pub struct ShipArt {
    pub texture: Texture2D,
    pub frames: u32,
}

impl Art {
    // Carga una vez, después de que Macroquad haya creado la ventana.
    pub async fn load() -> Self {
        let ship = match texture(SHIP_SHEET, FilterMode::Nearest).await {
            Some(texture)
                if SHIP_FRAMES > 0 && (texture.width() as u32).is_multiple_of(SHIP_FRAMES) =>
            {
                Some(ShipArt {
                    texture,
                    frames: SHIP_FRAMES,
                })
            }
            sheet => {
                if sheet.is_some() {
                    eprintln!(
                        "{SHIP_SHEET}: el ancho debe dividirse en {SHIP_FRAMES} fotogramas iguales (al menos uno)"
                    );
                }
                texture(SHIP, FilterMode::Nearest)
                    .await
                    .map(|texture| ShipArt { texture, frames: 1 })
            }
        };

        Self {
            background: texture(BACKGROUND, FilterMode::Linear).await,
            ship,
            portrait: texture(PORTRAIT, FilterMode::Nearest).await,
        }
    }
}

async fn texture(path: &str, filter: FilterMode) -> Option<Texture2D> {
    // load_image devuelve un error si el PNG está dañado, en lugar de interrumpir el juego.
    match load_image(path).await {
        Ok(image) => {
            let texture = Texture2D::from_image(&image);
            texture.set_filter(filter);
            Some(texture)
        }
        Err(macroquad::Error::FileError {
            kind: miniquad::fs::Error::IOError(error),
            ..
        }) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            eprintln!("No se pudo cargar {path}: {error}");
            None
        }
    }
}
