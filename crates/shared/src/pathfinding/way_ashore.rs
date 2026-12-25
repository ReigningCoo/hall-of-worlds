//! Where a route starts for someone out of their depth, far from the side.

use crate::dungeon::{Cell, Level};

/// How far off the side is looked for, in cells.
const FURTHEST: i64 = 40;

/// The nearest cells to `start`, in rings, that `straight_to` can reach in one
/// line, if `start` is deep water or a hole: over more of it, however far
/// (`clearance::Passage::flounders`).
pub(super) fn way_ashore<T>(
    level: &Level,
    start: (i64, i64),
    straight_to: impl Fn((i64, i64)) -> Option<T>,
) -> Vec<T> {
    let here = level.cell(start.0, start.1);
    if !here.is_deep_water() && here != Cell::Hole {
        return Vec::new();
    }
    for ring in 2..=FURTHEST {
        let around = (-ring..=ring).flat_map(|dy| {
            let whole_row = dy.abs() == ring;
            let step = if whole_row { 1 } else { 2 * ring };
            (-ring..=ring)
                .step_by(step as usize)
                .map(move |dx| (start.0 + dx, start.1 + dy))
        });
        let found: Vec<T> = around.filter_map(&straight_to).collect();
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}
