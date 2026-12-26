//! The cells without footing a creature's middle passes over on a move.

use crate::dungeon::{Level, line_hits_box};
use crate::spot::{HALF_SPAN, Spot};

/// How far from a cell's middle its inside reaches: a line along an edge or
/// through a corner doesn't cross the cell.
const INNER: i64 = HALF_SPAN - 1;

/// The cells without `footing` that the line from `from` to `to` crosses the
/// inside of, or `None` once there are more than `most`. A line along the edge
/// between two cells crosses neither, so it is beside whichever has footing;
/// if neither has, it goes over one of them (one that can be jumped, if
/// either can).
pub(super) fn gaps(
    level: &Level,
    footing: &impl Fn(i64, i64) -> bool,
    (from, to): (Spot, Spot),
    most: usize,
) -> Option<Vec<(i64, i64)>> {
    let (min_x, min_y) = Spot::new(from.x.min(to.x), from.y.min(to.y)).cell();
    let (max_x, max_y) = Spot::new(from.x.max(to.x), from.y.max(to.y)).cell();
    let mut gaps = Vec::new();
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if footing(x, y) {
                continue;
            }
            let here = (x, y);
            let gap = if crosses((from, to), here, here) {
                Some(here)
            } else {
                // Between it and the one west or north of it.
                [(x - 1, y), (x, y - 1)]
                    .into_iter()
                    .find(|&beside| {
                        !footing(beside.0, beside.1)
                            && !crosses((from, to), beside, beside)
                            && crosses((from, to), beside, here)
                    })
                    .map(|beside| match level.cell(x, y).is_jumpable() {
                        true => here,
                        false => beside,
                    })
            };
            gaps.extend(gap);
            if gaps.len() > most {
                return None;
            }
        }
    }
    Some(gaps)
}

/// Whether the line from `from` to `to`, over these `gaps`, comes onto ground
/// with `footing` and goes on over a gap after it.
pub(super) fn goes_back_in(
    footing: &impl Fn(i64, i64) -> bool,
    (from, to): (Spot, Spot),
    gaps: &[(i64, i64)],
) -> bool {
    // How far along a cell the line crosses is: it only ever goes one way
    // east or west, and one way north or south.
    let (east, south) = ((to.x - from.x).signum(), (to.y - from.y).signum());
    let along = |(x, y): (i64, i64)| x * east + y * south;
    let Some(last) = gaps.iter().map(|&gap| along(gap)).max() else {
        return false;
    };
    let (min_x, min_y) = Spot::new(from.x.min(to.x), from.y.min(to.y)).cell();
    let (max_x, max_y) = Spot::new(from.x.max(to.x), from.y.max(to.y)).cell();
    (min_y..=max_y)
        .flat_map(|y| (min_x..=max_x).map(move |x| (x, y)))
        .any(|at| along(at) < last && footing(at.0, at.1) && crosses((from, to), at, at))
}

/// Whether a line crosses the inside of the cells from `first` (the north
/// west one) to `last`.
fn crosses((from, to): (Spot, Spot), first: (i64, i64), last: (i64, i64)) -> bool {
    let low = Spot::middle_of(first).offset(-INNER, -INNER);
    let high = Spot::middle_of(last).offset(INNER, INNER);
    line_hits_box(
        (from.x, from.y),
        (to.x, to.y),
        (low.x, low.y),
        (high.x, high.y),
    )
}
