//! Taking what a run uses from what is carried: so many of a counted kind
//! from any stacks, so many of one counted stack, or grams of stock (the
//! rest kept as a smaller piece). A failed run takes only half of each
//! (`spent`), so what it gives back was never touched.

use shared::craft::{MaterialUse, Taken, take_material};
use shared::item::{Item, ItemKind};

use crate::connections::hands::Hands;
use crate::ids::new_id;

/// How much of `amount` a run uses up: all of it, or, `failed`, what is left
/// once half (rounded down) is given back (owner, 2026-12-24).
pub(super) fn spent(amount: u32, failed: bool) -> u32 {
    match failed {
        true => amount.div_ceil(2),
        false => amount,
    }
}

/// Takes `count` of `kind` from carried stacks, the smallest first; whether
/// there were that many.
pub(super) fn take_kind(hands: &mut impl Hands, kind: ItemKind, count: u32) -> bool {
    let mut left = count;
    while left > 0 {
        let Some(stack) = hands.inventory_mut().stack_to_use(kind) else {
            return false;
        };
        let have = (hands.inventory().carried_piece(stack)).map_or(0, Item::count);
        let taken = left.min(have);
        if taken == 0 || !take_count(hands, stack, taken) {
            return false;
        }
        left -= taken;
    }
    true
}

/// Takes `count` of the carried stack `id`; whether it held that many.
pub(super) fn take_count(hands: &mut impl Hands, id: shared::id::Id, count: u32) -> bool {
    if count == 0 {
        return true;
    }
    let Some(part) = hands.inventory_mut().lift_count(id, count, &mut new_id) else {
        return false;
    };
    hands.inventory_mut().hand_over(part).is_some()
}

/// Takes what a run uses of the carried stock `piece` (`used.grams` with its
/// waste, or `spent` of that), keeping the rest; whether it held enough.
pub(super) fn take_grams(
    hands: &mut impl Hands,
    piece: &Item,
    used: MaterialUse,
    failed: bool,
) -> bool {
    let used = MaterialUse {
        grams: spent(used.taken(), failed),
        waste_percent: 0,
    };
    let mut left = piece.clone();
    match take_material(&mut left, used, new_id()) {
        Some(Taken::Whole) => hands
            .inventory_mut()
            .take_one(piece.id, &mut new_id)
            .is_some(),
        Some(Taken::Cut(_)) => {
            hands.inventory_mut().replace_carried(left);
            true
        }
        None => false,
    }
}

/// Takes `amount` of `piece`: grams of stock (an ingot), else a count.
pub(super) fn take_amount(hands: &mut impl Hands, piece: &Item, amount: u32) -> bool {
    match piece.stock() {
        Some(_) => {
            let used = MaterialUse {
                grams: amount,
                waste_percent: 0,
            };
            amount == 0 || take_grams(hands, piece, used, false)
        }
        None => take_count(hands, piece.id, amount),
    }
}
