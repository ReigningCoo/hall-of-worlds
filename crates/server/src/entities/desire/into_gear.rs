//! Taking something worth it into a mob's gear (mob combat abilities plan
//! PR 7): a weapon, armour or shield put on in place of what it takes off,
//! which it lets go of; a potion or ammunition put with what it carries,
//! stacking with its own.

use shared::behaviour::Desire;
use shared::item::{Inventory, Item, StackLimits};

use super::have::put_on;
use crate::ids::new_id;

/// Takes `item`, wanted for `desire`, into `gear`: what it let go of, or
/// `item` back if it can't be taken.
#[allow(clippy::result_large_err)] // Handing it back whole is the point.
pub(in crate::entities) fn into_gear(
    gear: &mut Inventory,
    desire: Desire,
    item: Item,
) -> Result<Vec<Item>, Item> {
    match desire {
        Desire::Weapons | Desire::Armour => {
            let (after, off) = put_on(gear, item)?;
            *gear = after;
            Ok(off)
        }
        _ => (gear.give(item, StackLimits::default(), &mut new_id)).map(|()| Vec::new()),
    }
}
