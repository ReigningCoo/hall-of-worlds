//! Abilities in the menu of choices (`common::FabMenu`): Attack and Ranged
//! Attack on anyone who can be fought (`Hostile`), Cast ▸ with the bar's
//! spells for a creature (`Creature`), friend or enemy. Picked, the creature
//! is the target and the ability is queued as if pressed (`Manual`), so
//! Attack and spells walk into reach first as they always do; Ranged Attack
//! out of range walks into range here (`chosen.rs`).

mod cast;
mod chosen;
mod fight;

pub(super) use cast::offer_cast;
pub(super) use chosen::take_chosen;
pub(super) use fight::offer_fighting;

use shared::id::Id;

use crate::common::{FabCategory, FabMenu, FabThing};

/// The group item holding the bar's spells, and each spell's key before its
/// slot on the bar.
const CAST: &str = "cast";
const CAST_SLOT: &str = "cast.";
const ATTACK: &str = "fight.attack";
const RANGED: &str = "fight.ranged";

/// The creature the menu is about, if it has `category`.
fn creature(menu: &FabMenu, category: FabCategory) -> Option<Id> {
    let target = menu.target().filter(|target| target.has(category))?;
    match target.thing {
        FabThing::Creature(id) => Some(id),
        _ => None,
    }
}

/// An icon's name in `assets/icons` from its path ("icons/lorc/x.png").
fn icon_name(path: &'static str) -> &'static str {
    let path = path.strip_prefix("icons/").unwrap_or(path);
    path.strip_suffix(".png").unwrap_or(path)
}

#[cfg(test)]
mod tests;
