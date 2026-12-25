//! Distances the searches go by.

use crate::movement::{DIAGONAL_COST, STRAIGHT_COST};

/// The least a route between two points can cost: what walking it would, with
/// nothing in the way. Never more than the real cost, which A* relies on to
/// find the quickest route. (If terrain faster than floor is ever added, this
/// must assume it.)
pub(super) fn estimate(from: (i64, i64), to: (i64, i64)) -> u32 {
    let (dx, dy) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
    let (long, short) = (dx.max(dy) as u32, dx.min(dy) as u32);
    (long - short) * STRAIGHT_COST + short * DIAGONAL_COST
}

/// `estimate` where the cheapest ground costs `per_mille` thousandths of plain floor:
/// worked out wide, as a goal may be right across the planet.
pub(super) fn least_cost(from: (i64, i64), to: (i64, i64), per_mille: u32) -> u32 {
    (u64::from(estimate(from, to)) * u64::from(per_mille) / 1000) as u32
}

pub(super) fn distance_squared(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)
}
