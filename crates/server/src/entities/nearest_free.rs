//! The nearest free cell a mob can stand on.

use shared::clearance::Footing;
use shared::dungeon::Level;
use shared::movement::mob_can_stand_by;

/// The nearest walkable cell to this one that isn't taken, not far off, and
/// never where a fire burns, lit or not.
pub(super) fn nearest_free(
    level: &Level,
    cell: (i64, i64),
    taken: impl Fn((i64, i64)) -> bool,
) -> Option<(i64, i64)> {
    nearest_free_by(level, Footing::Walks, cell, taken)
}

/// `nearest_free` for a mob standing on `footing` (a swan's may be water).
pub(super) fn nearest_free_by(
    level: &Level,
    footing: Footing,
    cell: (i64, i64),
    taken: impl Fn((i64, i64)) -> bool,
) -> Option<(i64, i64)> {
    const FURTHEST: i64 = 8;
    (1..=FURTHEST).find_map(|reach| {
        (-reach..=reach).find_map(|dy| {
            (-reach..=reach).find_map(|dx| {
                let spot = (cell.0 + dx, cell.1 + dy);
                let on_edge = dx.abs().max(dy.abs()) == reach;
                (on_edge
                    && mob_can_stand_by(level, footing, spot.0, spot.1)
                    && !level.has_fireplace_at(spot.0, spot.1)
                    && !taken(spot))
                .then_some(spot)
            })
        })
    })
}
