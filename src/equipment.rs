use macroquad::prelude::*;

use crate::profile::{MAX_RANK, MAX_WEAPON_LICENSES, Profile};

pub const FREE_WEAPON_LEVELS: u8 = 2;
pub const MAX_WEAPON: u8 = FREE_WEAPON_LEVELS + MAX_WEAPON_LICENSES;
pub const WEAPON_NAMES: [&str; MAX_WEAPON as usize] = [
    "Disparo doble",
    "Apertura estrecha",
    "Láser continuo",
    "Apertura amplia",
    "Misiles dobles",
    "Disparo cuádruple",
];
pub const SHIELD_TIME: f32 = 5.0;
pub const FIRING_SPEED_FACTOR: f32 = 0.84;
// Cada punto de vida de los enemigos tiene diez unidades internas para permitir daño fraccional.
pub const HP_UNIT: u16 = 10;

#[derive(Clone, Copy)]
pub enum ShopUpgrade {
    Cadence,
    Cannons,
    Handling,
    Tank,
    Magnet,
    WeaponLicense,
    Refuel,
    Armour,
}

impl ShopUpgrade {
    pub const ITEMS: [Self; 8] = [
        Self::Cadence,
        Self::Cannons,
        Self::Handling,
        Self::Tank,
        Self::Magnet,
        Self::WeaponLicense,
        Self::Refuel,
        Self::Armour,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cadence => "Cadencia",
            Self::Cannons => "Cañones",
            Self::Handling => "Maniobrabilidad",
            Self::Tank => "Depósito",
            Self::Magnet => "Imán de monedas",
            Self::WeaponLicense => "Licencias de arma",
            Self::Refuel => "Repostar medio depósito",
            Self::Armour => "Blindaje",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Cadence => "Ritmo de tiro · Permanente",
            Self::Cannons => "Daño por bala · Permanente",
            Self::Handling => "Velocidad base · Permanente",
            Self::Tank => "Capacidad de combustible · Permanente",
            Self::Magnet => "Alcance de recogida de monedas · Permanente",
            Self::WeaponLicense => "Desbloqueo permanente · Recógelo en vuelo",
            Self::Refuel => "Recarga hasta media barra · Una vez por visita",
            Self::Armour => "Absorbe un golpe · Solo para este intento",
        }
    }

    pub fn rank(self, profile: &Profile) -> Option<u8> {
        match self {
            Self::Cadence => Some(profile.cadence),
            Self::Cannons => Some(profile.damage),
            Self::Handling => Some(profile.speed),
            Self::Tank => Some(profile.tank),
            Self::Magnet => Some(profile.magnet),
            _ => None,
        }
    }

    pub fn price(self, profile: &Profile) -> u32 {
        let (base, step) = match self {
            Self::Cadence => (90, 18),
            Self::Cannons => (120, 22),
            Self::Handling => (100, 18),
            Self::Tank | Self::Magnet => (95, 18),
            Self::WeaponLicense => {
                return [480, 760, 1150, 1650]
                    .get(usize::from(profile.weapon_licenses))
                    .copied()
                    .unwrap_or(0);
            }
            Self::Refuel => return 30,
            Self::Armour => return 35,
        };
        let rank = u32::from(self.rank(profile).unwrap_or_default());
        base + step * rank + 2 * rank.pow(2)
    }

    pub fn unavailable(
        self,
        profile: &Profile,
        player: &Player,
        refuel_used: bool,
    ) -> Option<&'static str> {
        match self {
            Self::Armour if player.armour => Some("Equipado"),
            Self::Refuel if refuel_used => Some("Ya repostado"),
            Self::Refuel if player.fuel >= profile.max_fuel() => Some("Depósito lleno"),
            Self::WeaponLicense if profile.weapon_cap() == MAX_WEAPON => Some("Todo abierto"),
            _ if self.rank(profile) == Some(MAX_RANK) => Some("Nivel máximo"),
            _ => None,
        }
    }

    pub fn apply(self, profile: &mut Profile, player: &mut Player) {
        match self {
            Self::Cadence => profile.cadence += 1,
            Self::Cannons => profile.damage += 1,
            Self::Handling => profile.speed += 1,
            Self::Tank => profile.tank += 1,
            Self::Magnet => profile.magnet += 1,
            Self::WeaponLicense => profile.weapon_licenses += 1,
            Self::Refuel => player.add_fuel(profile.max_fuel() / 2.0, profile),
            Self::Armour => player.armour = true,
        }
    }
}

impl Profile {
    pub fn weapon_cap(&self) -> u8 {
        FREE_WEAPON_LEVELS + self.weapon_licenses
    }

    pub fn max_fuel(&self) -> f32 {
        3.0 + f32::from(self.tank) * 0.225
    }

    pub fn bullet_damage(&self) -> u16 {
        7 + u16::from(self.damage)
    }

    pub fn shot_interval(&self) -> f32 {
        0.36 - f32::from(self.cadence) * 0.007
    }

    pub fn coin_radius(&self) -> f32 {
        55.0 + f32::from(self.magnet) * 6.5
    }
}

pub struct Player {
    pub position: Vec2,
    pub lives: u8,
    pub shield_time: f32,
    pub armour: bool,
    pub weapon: u8,
    pub fuel: f32,
    pub boosting: bool,
    pub invulnerable: f32,
    pub respawn: f32,
    pub shot_delay: f32,
}

impl Player {
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            lives: 3,
            shield_time: 0.0,
            armour: false,
            weapon: 0,
            fuel: 0.0,
            boosting: false,
            invulnerable: 0.0,
            respawn: 0.0,
            shot_delay: 0.0,
        }
    }

    pub fn start_sector(&mut self, position: Vec2) {
        self.position = position;
        self.shot_delay = 0.0;
        self.respawn = 0.0;
        self.invulnerable = 0.0;
        self.boosting = false;
    }

    pub fn add_fuel(&mut self, amount: f32, profile: &Profile) {
        self.fuel = (self.fuel + amount).min(profile.max_fuel());
    }

    pub fn travel(&mut self, movement: Vec2, boost: bool, dt: f32, profile: &Profile) -> Vec2 {
        let speed = 224.0 + f32::from(profile.speed) * 6.0;
        let boost_time = if boost && movement != Vec2::ZERO {
            self.fuel.min(dt)
        } else {
            0.0
        };
        self.fuel -= boost_time;
        self.boosting = boost_time > 0.0;
        movement * (speed * dt + 185.0 * boost_time)
    }
}
