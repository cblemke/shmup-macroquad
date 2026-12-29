use macroquad::prelude::Rect;

use crate::equipment::{MAX_WEAPON, ShopUpgrade};
use crate::input::Input;
use crate::profile::Profile;
use crate::stage::STAGES;

use super::{Game, Mode, Phase};

pub const TITLE_RESTORE_BUTTON: Rect = Rect::new(117.0, 550.0, 306.0, 32.0);
pub const RESTORE_CANCEL_BUTTON: Rect = Rect::new(86.0, 358.0, 368.0, 43.0);
pub const RESTORE_ACCEPT_BUTTON: Rect = Rect::new(86.0, 408.0, 368.0, 43.0);
pub const PAUSE_RESUME_BUTTON: Rect = Rect::new(86.0, 336.0, 368.0, 40.0);
pub const PAUSE_TITLE_BUTTON: Rect = Rect::new(86.0, 384.0, 368.0, 40.0);

pub fn mode_button(index: usize) -> Rect {
    Rect::new(109.0, 420.0 + index as f32 * 42.0, 322.0, 37.0)
}

pub fn sector_button(index: usize) -> Rect {
    Rect::new(86.0, 200.0 + index as f32 * 36.0, 368.0, 32.0)
}

impl Game {
    pub(super) fn update_title(&mut self, input: Input) {
        self.selected =
            (self.selected as i32 + input.navigate).rem_euclid(Mode::OPTIONS.len() as i32) as usize;
        if let Some(index) =
            (0..Mode::OPTIONS.len()).find(|&index| clicked(input, mode_button(index)))
        {
            self.selected = index;
        } else if !input.confirm {
            return;
        }

        self.mode = Mode::OPTIONS[self.selected];
        if self.mode == Mode::Free {
            self.campaign_profile = Some(self.profile);
            self.profile = Profile::default();
            self.phase = Phase::SectorSelect;
            self.selected = 0;
        } else if self.profile.credits == 0 {
            self.start_level(1);
        } else {
            self.open_shop(1);
            self.selected = ShopUpgrade::ITEMS.len();
        }
    }

    pub(super) fn update_sector_select(&mut self, input: Input) {
        if input.menu {
            *self = Self::new(self.profile_to_save());
            return;
        }
        self.selected =
            (self.selected as i32 + input.navigate).rem_euclid(STAGES.len() as i32) as usize;
        if let Some(index) = (0..STAGES.len()).find(|&index| clicked(input, sector_button(index))) {
            self.selected = index;
        } else if !input.confirm {
            return;
        }
        self.open_shop(self.selected + 1);
    }

    pub(super) fn update_restore(&mut self, input: Input) {
        self.selected = (self.selected as i32 + input.navigate).rem_euclid(2) as usize;
        if input.menu
            || clicked(input, RESTORE_CANCEL_BUTTON)
            || (input.confirm && self.selected == 0)
        {
            self.phase = Phase::Title;
            self.selected = 0;
            self.message = "";
        } else if clicked(input, RESTORE_ACCEPT_BUTTON) || (input.confirm && self.selected == 1) {
            self.restore_requested = true;
        }
    }

    pub fn finish_restore(&mut self, saved: bool) {
        self.restore_requested = false;
        if saved {
            *self = Self::new(Profile::default());
            self.message = "Progreso restaurado";
        } else {
            self.message = "No se pudo restaurar el progreso";
        }
    }

    pub(super) fn open_shop(&mut self, next_level: usize) {
        self.phase = Phase::Shop;
        self.shop_next_level = next_level;
        self.selected = 0;
        self.refuel_used = false;
        self.message = "";
    }

    pub fn shop_launch_row(&self) -> usize {
        ShopUpgrade::ITEMS.len() + usize::from(self.mode == Mode::Free)
    }

    pub(super) fn update_shop(&mut self, input: Input) {
        let launch = self.shop_launch_row();
        self.selected =
            (self.selected as i32 + input.navigate).rem_euclid((launch + 1) as i32) as usize;
        if !input.confirm {
            return;
        }
        if self.selected == launch {
            self.start_level(self.shop_next_level);
            return;
        }
        let Some(&upgrade) = ShopUpgrade::ITEMS.get(self.selected) else {
            self.player.weapon = (self.player.weapon + 1) % (MAX_WEAPON + 1);
            self.message = "Potenciador de vuelo seleccionado";
            return;
        };
        let price = if self.mode == Mode::Free {
            0
        } else {
            upgrade.price(&self.profile)
        };
        self.message = if let Some(reason) =
            upgrade.unavailable(&self.profile, &self.player, self.refuel_used)
        {
            reason
        } else if self.profile.credits < price {
            "No tienes suficientes monedas"
        } else {
            self.profile.credits -= price;
            upgrade.apply(&mut self.profile, &mut self.player);
            if !matches!(upgrade, ShopUpgrade::Refuel) {
                self.stats.upgrades += 1;
            }
            if matches!(upgrade, ShopUpgrade::Refuel) {
                self.refuel_used = self.mode != Mode::Free;
                "Medio depósito recargado"
            } else {
                "Mejora instalada"
            }
        };
    }
}

pub(super) fn clicked(input: Input, button: Rect) -> bool {
    input
        .click
        .is_some_and(|position| button.contains(position))
}
