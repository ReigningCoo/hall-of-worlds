//! `Checker`: everything checking the row reads (what is carried, the
//! skills, the workshop), so the side, the run and the debug method check
//! it alike.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::glassblowing::GlassChecked;

use super::bench::Bench;
use super::here::Works;
use super::order::Unready;
use crate::character::CharacterSheet;
use crate::inventory::Carried;

#[derive(SystemParam)]
pub(super) struct Checker<'w> {
    pub(super) carried: Res<'w, Carried>,
    pub(super) sheet: Res<'w, CharacterSheet>,
    pub(super) works: Res<'w, Works>,
}

impl Checker<'_> {
    /// What one run of the row does here, or why not.
    pub(super) fn check(&self, bench: &Bench) -> Result<GlassChecked, Unready> {
        bench.check(&self.carried.0, &self.works.0, &self.sheet.0.skills)
    }

    /// How many runs what is carried is enough for (`Bench::most_runs`).
    pub(super) fn most_runs(&self, bench: &Bench, checked: Option<&GlassChecked>) -> u32 {
        let with = (&self.carried.0, &self.works.0, &self.sheet.0.skills);
        bench.most_runs(with, checked)
    }

    /// Whether what the check reads has changed.
    pub(super) fn changed(&self) -> bool {
        self.carried.is_changed() || self.sheet.is_changed() || self.works.is_changed()
    }
}
