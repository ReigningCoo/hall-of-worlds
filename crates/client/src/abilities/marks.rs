//! How each ability is being used, worked out once for the action bar and the
//! Abilities page alike: used by itself (automatic on the bar), on (a toggle
//! such as Sneak, or a panel's ability while its panel is open), queued to be
//! used by hand.

use shared::ability::{Ability, ActionBar, BarThing};
use shared::item::Inventory;

use bevy::prelude::*;

use super::broken::broken_abilities;
use super::ferment::Fermenting;
use super::manual::Manual;
use super::press_juice::JuiceChooser;
use super::press_oil::PressChooser;
use crate::common::{DetectingTraps, OpenPanels, Searching, Sneaking};
use crate::dom::AbilityMarks;

/// The toggles' states as systems ask for them: Sneak's, Search's and
/// Detect Traps'.
pub(super) type Toggles<'w> = (
    Res<'w, Sneaking>,
    Res<'w, Searching>,
    Res<'w, DetectingTraps>,
);

/// The abilities in each state now, compared to know when to draw again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Marks {
    auto: Vec<BarThing>,
    on: Vec<Ability>,
    queued: Vec<BarThing>,
    /// Those done with something broken (`broken.rs`).
    broken: Vec<Ability>,
}

impl Marks {
    /// The states now, from the bar, what was chosen by hand, the toggles
    /// (Sneak and Search) and the panels open.
    pub(super) fn now(
        bar: &ActionBar,
        manual: &Manual,
        toggles: (Sneaking, Searching, DetectingTraps),
        panels: &OpenPanels,
    ) -> Self {
        let auto = (bar.slots.iter().flatten())
            .filter(|held| held.auto)
            .map(|held| held.thing)
            .collect();
        let on = Ability::ALL
            .into_iter()
            .filter(|&ability| is_on(ability, toggles, panels))
            .collect();
        Self {
            auto,
            on,
            queued: manual.queued.iter().copied().collect(),
            broken: Vec::new(),
        }
    }

    /// With what is done with something broken marked, by what is carried.
    pub(super) fn with_broken(mut self, carried: &Inventory) -> Self {
        self.broken = broken_abilities(carried);
        self
    }

    /// How this ability or spell is being used.
    pub(super) fn of(&self, thing: impl Into<BarThing>) -> AbilityMarks {
        let thing = thing.into();
        AbilityMarks {
            auto: self.auto.contains(&thing),
            on: thing
                .ability()
                .is_some_and(|ability| self.on.contains(&ability)),
            queued: self.queued.contains(&thing),
            broken: (thing.ability()).is_some_and(|ability| self.broken.contains(&ability)),
        }
    }
}

/// Whether an ability shows as on: a toggle that is (Sneak or Search), or one
/// whose panel is open.
fn is_on(
    ability: Ability,
    (sneaking, searching, detecting): (Sneaking, Searching, DetectingTraps),
    panels: &OpenPanels,
) -> bool {
    let toggled = match ability {
        Ability::Sneak => sneaking.0,
        Ability::Search => searching.0,
        Ability::DetectTraps => detecting.0,
        _ => false,
    };
    toggled || panels.is_open(ability)
}

/// Says whether this module's own panels (Press Oil's, Press Juice's,
/// Ferment's) are open, as `alchemy` and `cooking` say of theirs.
pub(super) fn tell_own_panels(
    (press, juice, fermenting): (Res<PressChooser>, Res<JuiceChooser>, Res<Fermenting>),
    mut panels: ResMut<OpenPanels>,
) {
    OpenPanels::tell(&mut panels, Ability::PressOil, press.open);
    OpenPanels::tell(&mut panels, Ability::PressJuice, juice.open);
    OpenPanels::tell(&mut panels, Ability::Ferment, fermenting.open);
}

#[cfg(test)]
mod tests;
