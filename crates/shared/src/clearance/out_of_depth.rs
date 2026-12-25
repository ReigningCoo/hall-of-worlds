//! Someone left where they have no footing: in deep water when the ice under
//! them thaws, or over water or a hole when a Levitate ends.

use crate::dungeon::{Cell, Level};

/// How much longer a move takes for someone out of their depth, in
/// thousandths, on top of wading. First guess.
pub const FLOUNDER_PER_MILLE: u32 = 2000;

/// Whether someone with no footing at `start` may go on over `cell`: deep
/// water from deep water, or a hole from a hole, so they can always reach the
/// side however far it is. Never lava, nor from one into the other.
pub(super) fn flounders_over(level: &Level, start: (i64, i64), cell: (i64, i64)) -> bool {
    let (from, over) = (level.cell(start.0, start.1), level.cell(cell.0, cell.1));
    (from.is_deep_water() && over.is_deep_water()) || (from == Cell::Hole && over == Cell::Hole)
}
