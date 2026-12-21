//! Where a belt item goes when it isn't let go on a slot of its own (owner,
//! 2026-12-21): dropped anywhere on the clothes, or a double click or two taps
//! on it. The first free place of its kind; with none, in place of the worst
//! tied thing of the same kind, if it is better (a better keyring for the one
//! there, the worst pouch for a better one); else refused.

use shared::id::Id;
use shared::item::{Inventory, Item, MoveRefused, hangs_from_belt};

use super::{MOST_SLOTS, check_place};

/// Whether this can be tied to the belt at all: a bag or pouch made for one, a
/// holder, a weapon's holder or a belt tool (a lantern).
pub(in crate::inventory) fn ties_to_belt(item: &Item) -> bool {
    let def = item.kind.def();
    def.belt_tool || def.container.is_some_and(|inside| inside.on_belt)
}

/// The place (as `BagSlotNode` numbers them) this carried belt item would be
/// tied to, or why none.
pub(in crate::inventory) fn belt_place(carried: &Inventory, id: Id) -> Result<u8, MoveRefused> {
    let item = carried.find(id).ok_or(MoveRefused::NoSuchItem)?;
    if !ties_to_belt(item) || carried.is_tied(id) || carried.is_worn(id) {
        return Err(MoveRefused::NotForBelt);
    }
    let hangs = hangs_from_belt(item);
    let def = item.kind.def();
    let one_of_a_kind = !hangs && (def.belt_tool || def.container.is_some_and(|c| c.holder));
    let quality = item.quality.unwrap_or_default();
    let tied: Vec<&Item> = carried.tied_in(hangs).collect();
    let same = || {
        (tied.iter().enumerate())
            .filter(|(_, other)| other.kind == item.kind)
            .min_by_key(|(_, other)| other.quality.unwrap_or_default())
    };
    let slot = if let Some((slot, old)) = same().filter(|_| one_of_a_kind) {
        // Only one of these goes on: a better one takes its place.
        if quality <= old.quality.unwrap_or_default() {
            return Err(MoveRefused::HolderTied);
        }
        slot
    } else if tied.len() < carried.slots_for(hangs) {
        tied.len()
    } else {
        match same() {
            Some((slot, old)) if quality > old.quality.unwrap_or_default() => slot,
            _ => return Err(MoveRefused::NoSlot),
        }
    };
    let place = slot as u8 + if hangs { MOST_SLOTS as u8 } else { 0 };
    check_place(carried, id, place).map(|()| place)
}

/// Why a carried belt item, not tied, can't go on the belt by `belt_place`:
/// the words for something let go on the clothes that can't be worn either.
pub(in crate::inventory) fn belt_refusal(carried: &Inventory, id: Id) -> Option<MoveRefused> {
    let item = carried.find(id)?;
    let candidate = ties_to_belt(item) && !carried.is_tied(id) && !carried.is_worn(id);
    candidate.then(|| belt_place(carried, id).err()).flatten()
}

#[cfg(test)]
mod tests;
