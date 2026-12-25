//! What the store keeps of dark gates' void guards: how many they face, and
//! who has fallen. The mobs themselves are `entities::guards`'.

use shared::dark_gate::{GUARD_RETURNS_TICKS, Guards};
use std::collections::BTreeSet;

use super::GateStore;
use crate::storage::GuardsSave;

/// The guards of a planet's broken gate as they are now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GuardsNow {
    pub guards: Guards,
    /// How many quarters of a player they were last made against: none if
    /// nobody has been near while it was dark.
    pub against: u32,
    /// Those that have fallen and may not come back yet.
    pub down: BTreeSet<u32>,
}

impl GateStore {
    /// Who guards the planet's broken gate now, if one is.
    pub fn guards(&self, planet: u32) -> Option<GuardsNow> {
        let kept = self.kept();
        let now = self.now(&kept);
        let relit = kept.relit.get(&planet).copied();
        let (round, guards) = self.gates().guards(planet, relit, now)?;
        let saved = kept.guards.get(&planet).filter(|was| was.round == round);
        let down = saved.into_iter().flat_map(|saved| &saved.fallen);
        Some(GuardsNow {
            guards,
            against: saved.map_or(0, |saved| saved.against),
            down: (down.filter(|&(_, &until)| now < until))
                .map(|(&slot, _)| slot)
                .collect(),
        })
    }

    /// They are being made against this many quarters of a player.
    pub fn guards_face(&self, planet: u32, against: u32) {
        self.change_guards(planet, |saved, _| saved.against = against);
    }

    /// Guard `slot` has fallen: it may come back after a while.
    pub fn guard_fell(&self, planet: u32, slot: u32) {
        self.change_guards(planet, |saved, now| {
            saved.fallen.retain(|_, until| now < *until);
            saved.fallen.insert(slot, now + GUARD_RETURNS_TICKS);
        });
    }

    /// Changes what is kept of the guards there now, saved at once if that
    /// changed anything.
    fn change_guards(&self, planet: u32, change: impl FnOnce(&mut GuardsSave, u64)) {
        let mut kept = self.kept();
        let now = self.now(&kept);
        let relit = kept.relit.get(&planet).copied();
        let Some((round, _)) = self.gates().guards(planet, relit, now) else {
            return;
        };
        let was = kept.guards.get(&planet);
        let mut saved = (was.filter(|was| was.round == round).cloned()).unwrap_or(GuardsSave {
            round,
            ..GuardsSave::default()
        });
        change(&mut saved, now);
        if was != Some(&saved) {
            kept.guards.insert(planet, saved);
            self.save(&kept);
        }
    }
}
