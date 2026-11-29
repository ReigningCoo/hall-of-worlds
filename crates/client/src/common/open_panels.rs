//! The abilities whose panels are open now: shown as on, on the action bar
//! and the Abilities page, as a toggle is; and why the item held can't be
//! let go on a panel where it is (`HeldRefusal`).

use bevy::prelude::*;
use shared::ability::Ability;

/// Which abilities' panels are open (Alchemy's, Cook's, Press Oil's, ...):
/// each panel's owner says whether its own is, `abilities` shows it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenPanels(Vec<Ability>);

impl OpenPanels {
    /// Whether this ability's panel is open.
    pub fn is_open(&self, ability: Ability) -> bool {
        self.0.contains(&ability)
    }

    /// Says whether this ability's panel is open, changing only when it
    /// differs.
    pub fn tell(panels: &mut ResMut<Self>, ability: Ability, open: bool) {
        if panels.is_open(ability) == open {
            return;
        }
        if open {
            panels.0.push(ability);
        } else {
            panels.0.retain(|&one| one != ability);
        }
    }
}

/// Why the item held can't be let go where it is, for this frame: a
/// crafting panel whose input box refuses it sets it (crafting panels plan
/// PR 4, after `dom::HoldObjects`), and `inventory` words it in the held
/// item's name tip, which would hide the box's own tip, and takes it back.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldRefusal(pub Option<&'static str>);
