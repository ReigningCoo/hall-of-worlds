//! Traps in the menu of choices (FAB menu plan PR 3): Disarm Trap on
//! anything a known trap is set in or on (`Trappable`, which a known trap
//! makes of anything), Work on a known safety or puzzle part and Link on one
//! of the player's own traps (`Safety`), and Set Trap here on ground that
//! can be walked to (`Walkable`). Each goes the way the ability or a click
//! does: asked beside the trap, walking there first (`pending.rs`); a safety
//! clicked (`safety.rs`); Set Trap's panel (`set_panel/`), with the place
//! already chosen, or the own trap already chosen to follow.

mod disarm;
mod safety;
mod set;

pub(super) use disarm::{disarm_chosen, offer_disarm};
pub(super) use safety::{offer_safety, safety_chosen};
pub(super) use set::{offer_set, set_chosen};

use bevy::prelude::*;

use super::disarm::nearest;
use super::known::KnownTraps;
use crate::common::{FabCategory, FabMenu, FabThing};

/// A menu just opened: whatever a known trap is in or on is `Trappable`,
/// and the player's own trap or a known safety there is `Safety`.
pub(super) fn find_traps(mut menu: ResMut<FabMenu>, known: Res<KnownTraps>) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    for thing in &mut open.things {
        if matches!(thing.thing, FabThing::Creature(_)) {
            continue;
        }
        let Some((x, y)) = thing.cell else {
            continue;
        };
        if nearest(&known.0, (x, y), 0).is_some() {
            thing.categories.add(FabCategory::Trappable);
        }
        let own = known.at(x, y).is_some_and(|trap| trap.own);
        if own || known.safety_at(x, y).is_some() || known.part_at(x, y).is_some() {
            thing.categories.add(FabCategory::Safety);
        }
    }
}
