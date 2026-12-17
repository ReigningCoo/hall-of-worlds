//! What is at any tile of the Hall, and its colour's hue.

use super::{GATE_SPACING, HALL_LENGTH, WALKWAY_ROWS};
use crate::hall::Side;

/// What a tile of the Hall is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// The marble walkway.
    Walkway,
    /// The floor a gate stands on, just beyond the walkway's edge.
    Gate(Side),
    /// Nothing: the void, with the walkway's edge falling away into it.
    Void,
}

/// `x` brought into `0..HALL_LENGTH`: the same tile, the Hall having come
/// round.
pub fn wrap_x(x: i64) -> i64 {
    x.rem_euclid(HALL_LENGTH)
}

/// What is at `(x, y)`. Rows `0..WALKWAY_ROWS` are walkway; the rows just
/// beyond them hold a gate every `GATE_SPACING` tiles, and void between. The
/// south side's gates stand `stagger` tiles along from the north's (owner,
/// 2026-12-16), so every gate faces a way into the inn across the walkway.
pub fn tile(x: i64, y: i64) -> Tile {
    if (0..WALKWAY_ROWS).contains(&y) {
        return Tile::Walkway;
    }
    let side = match y {
        -1 => Side::North,
        WALKWAY_ROWS => Side::South,
        _ => return Tile::Void,
    };
    if along_side(x, side) == 0 {
        Tile::Gate(side)
    } else {
        Tile::Void
    }
}

/// How far along the south side's gates are from the north's: half the
/// spacing, so the two sides are staggered.
pub const fn stagger(side: Side) -> i64 {
    match side {
        Side::North => 0,
        Side::South => GATE_SPACING / 2,
    }
}

/// How far `x` is past the last gate on `side` (`0..GATE_SPACING`).
pub(super) fn along_side(x: i64, side: Side) -> i64 {
    (wrap_x(x) - stagger(side)).rem_euclid(GATE_SPACING)
}

/// The hue of the marble at `x`, in degrees (`0..360`): once round the colour
/// wheel over the whole Hall, so it comes round again with the Hall and shows
/// roughly where along it you are. Only for looks.
pub fn hue(x: i64) -> f64 {
    wrap_x(x) as f64 / HALL_LENGTH as f64 * 360.0
}
