//! `Checker`: everything checking the row reads (what is carried, the
//! skills, the workshop, the Vat's room and the world's clock for a hide's
//! rot), so the side, the run and the debug method check it alike.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::item::MadeAt;
use shared::leatherwork::LeatherChecked;

use super::bench::Bench;
use super::here::Shop;
use super::order::{Checking, Unready};
use super::vat::Vat;
use crate::character::CharacterSheet;
use crate::common::{CurrentWorld, ServerClock};
use crate::inventory::Carried;

#[derive(SystemParam)]
pub(super) struct Checker<'w> {
    pub(super) carried: Res<'w, Carried>,
    pub(super) sheet: Res<'w, CharacterSheet>,
    pub(super) shop: Res<'w, Shop>,
    vat: Res<'w, Vat>,
    clock: Res<'w, ServerClock>,
    world: Option<Res<'w, CurrentWorld>>,
}

impl Checker<'_> {
    /// What the check needs besides the row and what is carried.
    fn checking(&self) -> Checking<'_> {
        let now = (self.world.as_ref()).map(|world| MadeAt {
            world: world.id,
            minute: self.clock.minutes as u64,
        });
        Checking {
            shop: &self.shop.0,
            skills: &self.sheet.0.skills,
            now,
            vat_room: self.vat.has_room(),
        }
    }

    /// What one run of the row does here, or why not.
    pub(super) fn check(&self, bench: &Bench) -> Result<LeatherChecked, Unready> {
        bench.check(&self.carried.0, &self.checking())
    }

    /// How many runs what is carried is enough for (`Bench::most_runs`).
    pub(super) fn most_runs(&self, bench: &Bench, checked: Option<&LeatherChecked>) -> u32 {
        bench.most_runs(&self.carried.0, &self.checking(), checked)
    }

    /// Whether what the check reads has changed (not the clock, which moves
    /// every frame).
    pub(super) fn changed(&self) -> bool {
        self.carried.is_changed()
            || self.sheet.is_changed()
            || self.shop.is_changed()
            || self.vat.is_changed()
    }
}
