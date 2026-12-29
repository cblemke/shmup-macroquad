use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub const MAX_RANK: u8 = 20;
pub const MAX_SPECIAL_RANK: u8 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub credits: u32,
    pub cadence: u8,
    pub magnet: u8,
    pub speed: u8,
    pub damage: u8,
    pub tank: u8,
    pub laser: u8,
    pub missiles: u8,
}

impl Profile {
    fn decode(text: &str) -> Option<Self> {
        let mut fields = text.split_whitespace();
        let version = fields.next()?;
        let legacy = matches!(version, "orbita-v1" | "orbita-v2" | "orbita-v3");
        let mut profile = Self {
            credits: fields.next()?.parse().ok()?,
            cadence: match version {
                "orbita-v1" => {
                    if fields.next()?.parse::<bool>().ok()? {
                        5
                    } else {
                        0
                    }
                }
                "orbita-v2" | "orbita-v3" | "orbita-v4" | "orbita-v5" => {
                    fields.next()?.parse().ok()?
                }
                _ => return None,
            },
            speed: fields.next()?.parse().ok()?,
            damage: fields.next()?.parse().ok()?,
            tank: fields.next()?.parse().ok()?,
            magnet: if version != "orbita-v1" {
                fields.next()?.parse().ok()?
            } else {
                0
            },
            ..Self::default()
        };
        match version {
            "orbita-v3" | "orbita-v4" => {
                let licenses: u8 = fields.next()?.parse().ok()?;
                if licenses > 4 {
                    return None;
                }
                // Las licencias de láser y apertura amplia pasan al láser;
                // las de misiles y disparo cuádruple pasan a los misiles.
                profile.laser = licenses.min(2);
                profile.missiles = licenses.saturating_sub(2);
            }
            "orbita-v5" => {
                profile.laser = fields.next()?.parse().ok()?;
                profile.missiles = fields.next()?.parse().ok()?;
            }
            _ => {}
        }
        if fields.next().is_some()
            || profile.laser > MAX_SPECIAL_RANK
            || profile.missiles > MAX_SPECIAL_RANK
        {
            return None;
        }
        for rank in [
            &mut profile.cadence,
            &mut profile.speed,
            &mut profile.damage,
            &mut profile.tank,
            &mut profile.magnet,
        ] {
            if legacy {
                *rank = rank.checked_mul(2)?;
            }
            if *rank > MAX_RANK {
                return None;
            }
        }
        Some(profile)
    }

    pub fn path() -> Option<PathBuf> {
        #[cfg(windows)]
        let data_dir = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        #[cfg(not(windows))]
        let data_dir = std::env::var_os("XDG_DATA_HOME")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            });
        Some(data_dir?.join("orbita").join("progreso.txt"))
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => Self::decode(&text).ok_or_else(|| {
                io::Error::new(ErrorKind::InvalidData, "perfil de Órbita no válido")
            }),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save(self, path: &Path) -> io::Result<()> {
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(
            &temporary,
            format!(
                "orbita-v5\n{} {} {} {} {} {} {} {}\n",
                self.credits,
                self.cadence,
                self.speed,
                self.damage,
                self.tank,
                self.magnet,
                self.laser,
                self.missiles
            ),
        )?;
        fs::rename(&temporary, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_replaces_the_profile_without_transient_equipment() {
        let folder =
            std::env::temp_dir().join(format!("orbita-profile-test-{}", std::process::id()));
        let path = folder.join("progreso.txt");
        assert_eq!(Profile::load(&path).unwrap(), Profile::default());
        let mut profile = Profile {
            credits: 401,
            cadence: 5,
            speed: 4,
            damage: 8,
            tank: 5,
            magnet: 3,
            laser: 6,
            missiles: 10,
        };
        profile.save(&path).unwrap();
        assert_eq!(Profile::load(&path).unwrap(), profile);
        profile.credits -= 30;
        profile.save(&path).unwrap();
        assert_eq!(Profile::load(&path).unwrap(), profile);
        assert!(Profile::decode("orbita-v1\n0 false 11 0 0").is_none());
        assert!(Profile::decode("orbita-v2\n0 0 1 4 2 11").is_none());
        assert!(Profile::decode("orbita-v3\n0 0 1 4 2 0 5").is_none());
        assert_eq!(Profile::decode("orbita-v2\n40 3 2 1 0 5").unwrap().laser, 0);
        let migrated = Profile::decode("orbita-v1\n401 true 4 8 5").unwrap();
        assert_eq!(
            migrated,
            Profile {
                credits: 401,
                cadence: 10,
                speed: 8,
                damage: 16,
                tank: 10,
                magnet: 0,
                laser: 0,
                missiles: 0,
            }
        );
        assert_eq!(
            Profile::decode("orbita-v3\n401 10 4 8 5 3 4").unwrap(),
            Profile {
                credits: 401,
                cadence: 20,
                speed: 8,
                damage: 16,
                tank: 10,
                magnet: 6,
                laser: 2,
                missiles: 2,
            }
        );
        assert!(Profile::decode("orbita-v4\n0 0 0 0 0 21 0").is_none());
        assert!(Profile::decode("orbita-v5\n0 0 0 0 0 0 0 11").is_none());
        fs::remove_dir_all(folder).unwrap();
    }
}
