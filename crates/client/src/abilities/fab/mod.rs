//! Abilities in the menu of choices (`common::FabMenu`): Attack and Ranged
//! Attack on anyone who can be fought (`Hostile`), Cast ▸ with the bar's
//! spells for a creature (`Creature`), friend or enemy; Tame on one that
//! is no one's companion (`tame.rs`). Picked, the creature
//! is the target and the ability is queued as if pressed (`Manual`), so
//! Attack and spells walk into reach first as they always do; Ranged Attack
//! out of range walks into range here (`chosen.rs`). On the level (PR 3):
//! Search, Fell Tree, Collect Water, Feed and Make Campfire (`level.rs`),
//! Shoot here and Cast ▸ with Point spells on the ground (`here.rs`), and
//! Extinguish on a fire (PR 4, `extinguish.rs`), each done beside its cell
//! facing it (`at_cell.rs`). On an item: Identify ▸ with the spellbook's
//! Identify spells, cast at it (FAB menu on items PR 2, `item.rs`).

mod at_cell;
mod cast;
mod chosen;
mod extinguish;
mod fight;
mod here;
mod item;
mod level;
mod relight;
mod tame;

pub(super) use at_cell::{GoingTo, act_on_arrival, change_of_mind};
pub(super) use cast::offer_cast;
pub(super) use chosen::take_chosen;
pub(super) use extinguish::{extinguish_chosen, offer_extinguish};
pub(super) use fight::offer_fighting;
pub(super) use here::{here_chosen, offer_here};
pub(super) use item::{ask_at_item, identify_chosen, offer_identify};
pub(super) use level::{level_chosen, offer_level};
pub(super) use relight::{offer_relight, relight_chosen};
pub(super) use tame::offer_tame;

use shared::id::Id;

use crate::common::{FabCategory, FabMenu, FabThing};

/// The group item holding the bar's spells, and each spell's key before its
/// slot on the bar.
const CAST: &str = "cast";
const CAST_SLOT: &str = "cast.";
const ATTACK: &str = "fight.attack";
const RANGED: &str = "fight.ranged";
const TAME: &str = "fight.tame";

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
