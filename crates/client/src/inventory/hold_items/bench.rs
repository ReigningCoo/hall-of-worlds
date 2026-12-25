//! Taking something off furniture (a bench, a rack, a chest) into what is
//! carried. The server puts it wherever it fits; it is shown where it was let
//! go until then. And which piece's panel is open, for quick moves into it.

use shared::id::Id;
use shared::item::{Inventory, Item, StackLimits};

use super::super::hold::{Held, Target, drop_move, stack_onto};
use crate::common::{Benches, TakesGifts};

/// The open panel of a chest, or of any furniture holding things, among what
/// takes gifts.
pub(in crate::inventory) fn chest_open<'a>(
    mut takes: impl Iterator<Item = &'a TakesGifts>,
) -> Option<Id> {
    let chest = |takes: &TakesGifts| Benches::at_of(takes.0).map(|_| takes.0);
    takes.find_map(chest)
}

/// Puts `item` where it was let go of: in a free place, or on a stack all of
/// it fits on. False, with nothing changed, if it can't go there.
pub(super) fn put_in_carried(
    item: Item,
    held: Held,
    aim: Target,
    carried: &mut Inventory,
    (limits, new_id): (StackLimits, &mut impl FnMut() -> Id),
) -> bool {
    if let Some(onto) = stack_onto(aim) {
        let mut after = carried.clone();
        let all = matches!(after.add_to_stack(item, onto, limits, new_id), Ok(None));
        if all {
            *carried = after;
        }
        return all;
    }
    drop_move(carried, held, aim)
        .is_some_and(|(to, x, y, rotation)| carried.add(item, to, x, y, rotation).is_ok())
}

#[cfg(test)]
mod tests;
