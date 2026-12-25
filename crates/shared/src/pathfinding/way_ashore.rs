//! Where a route starts for someone out of their depth, far from the side.

use crate::dungeon::{Cell, Level};

/// How far off the side is looked for, in cells.
const FURTHEST: i64 = 40;
/// How near the water or hole a cell counts as its side, in cells: the
/// biggest creatures have no room right beside it.
const SIDE: i64 = 2;

/// Every cell of the side round `start` that `straight_to` can reach in one
/// line, if `start` is deep water or a hole: over more of it, however far
/// (`clearance::Passage::flounders`). All of them, not only the nearest,
/// which may be an islet with no way on: the search takes the quickest.
pub(super) fn way_ashore<T>(
    level: &Level,
    start: (i64, i64),
    straight_to: impl Fn((i64, i64)) -> Option<T>,
) -> Vec<T> {
    let here = level.cell(start.0, start.1);
    if !here.is_deep_water() && here != Cell::Hole {
        return Vec::new();
    }
    let same = |(x, y): (i64, i64)| match level.cell(x, y) {
        Cell::Hole => here == Cell::Hole,
        cell => cell.is_deep_water() && here.is_deep_water(),
    };
    let is_side = |at: (i64, i64)| !same(at) && around(at, SIDE).any(same);
    around(start, FURTHEST)
        .filter(|&at| is_side(at))
        .filter_map(straight_to)
        .collect()
}

/// The cells up to `reach` from `(x, y)` each way, itself too, in rows.
fn around((x, y): (i64, i64), reach: i64) -> impl Iterator<Item = (i64, i64)> {
    (-reach..=reach).flat_map(move |dy| (-reach..=reach).map(move |dx| (x + dx, y + dy)))
}
