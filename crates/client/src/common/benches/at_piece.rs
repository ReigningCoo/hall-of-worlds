//! Walking up to a piece of furniture to use it, and turning to it.

use shared::dungeon::Level;
use shared::furniture::Piece;
use shared::spot::Spot;

/// The cell of `piece` nearest `at`.
pub fn nearest_cell(at: Spot, piece: &Piece) -> (i64, i64) {
    let distance = |cell: &(i64, i64)| at.distance_squared(Spot::middle_of(*cell));
    (piece.cells()).min_by_key(distance).unwrap_or(piece.at)
}

/// The walkable cell in front of `piece` (on the side it faces) nearest `at`,
/// to walk to; `None` if every one is blocked.
pub fn front_cell(level: &Level, at: Spot, piece: &Piece) -> Option<(i64, i64)> {
    let fronts = piece.cells().map(|cell| piece.facing.beside(cell));
    let fronts = fronts.filter(|&(x, y)| level.is_walkable(x, y) && !piece.covers((x, y)));
    fronts.min_by_key(|cell| at.distance_squared(Spot::middle_of(*cell)))
}
