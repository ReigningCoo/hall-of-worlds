//! How many runs in a row what is carried is enough for: each run is rolled
//! from the pieces then left, so one may take more or less than the one
//! before. The runs are done one after another on a copy of what is carried,
//! as the server will do them, rather than guessed from the first.

use shared::craft::{MaterialUse, Taken, take_material};
use shared::id::{Id, stand_ins};
use shared::item::{Inventory, Item, ItemKind};

/// How many runs, 1 to `most`: `first` is the first one checked, `take`
/// takes what a run uses from `left` (a copy of what there is), and `check`
/// checks the next with what is then left, `None` once it can't be run.
pub fn runs_in_a_row<S, C>(
    mut left: S,
    first: &C,
    most: u32,
    check: impl Fn(&S) -> Option<C>,
    take: impl Fn(&mut S, &C),
) -> u32 {
    take(&mut left, first);
    let mut runs = 1;
    while runs < most {
        let Some(next) = check(&left) else { break };
        take(&mut left, &next);
        runs += 1;
    }
    runs
}

/// Takes `used` from the carried piece `piece`, as `piece` is now, leaving
/// the rest.
pub fn take_grams(carried: &mut Inventory, piece: &Item, used: MaterialUse) {
    let mut left = piece.clone();
    let ids = &mut stand_ins();
    match take_material(&mut left, used, ids()) {
        Some(Taken::Whole) => drop(carried.take_named(piece.id, ids)),
        // Cut from the top of a stack, the rest isn't counted on.
        Some(Taken::Cut(_)) => {
            if !carried.replace_carried(left) {
                drop(carried.take_named(piece.id, ids));
            }
        }
        None => {}
    }
}

/// `grams` with nothing wasted.
pub fn no_waste(grams: u32) -> MaterialUse {
    MaterialUse {
        grams,
        waste_percent: 0,
    }
}

/// Takes `count` of the carried stack `stack`, at most what it holds.
pub fn take_count(carried: &mut Inventory, stack: Id, count: u32) {
    let have = carried.carried_piece(stack).map_or(0, Item::count);
    let part = carried.lift_count(stack, count.min(have), &mut stand_ins());
    if let Some(part) = part {
        carried.hand_over(part);
    }
}

/// Takes `count` of `kind` from carried stacks, the smallest first.
pub fn take_kind(carried: &mut Inventory, kind: ItemKind, mut count: u32) {
    while count > 0 {
        let stack = carried.stack_to_use(kind);
        let Some((id, have)) =
            stack.and_then(|id| Some((id, carried.carried_piece(id)?.count().min(count))))
        else {
            return;
        };
        take_count(carried, id, have);
        count -= have;
    }
}

#[cfg(test)]
mod tests;
