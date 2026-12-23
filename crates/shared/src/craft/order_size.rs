//! How large an order may be, in every craft: how many steps its row has and
//! how many carried things it names. Checked before anything is looked up, so
//! an order costs no more to refuse than to run.

use crate::id::Id;

/// The most steps a row may have: more than any craft's longest process.
pub const MOST_ORDER_STEPS: usize = 24;
/// The most carried things one order may name.
pub const MOST_ORDER_ITEMS: usize = 32;

/// Whether an order of `steps` steps naming `items` things is small enough.
pub fn order_fits(steps: usize, items: usize) -> bool {
    steps <= MOST_ORDER_STEPS && items <= MOST_ORDER_ITEMS
}

/// Whether anything is named twice.
pub fn named_twice(named: &[Id]) -> bool {
    (named.iter().enumerate()).any(|(at, id)| named[..at].contains(id))
}

#[cfg(test)]
mod tests;
