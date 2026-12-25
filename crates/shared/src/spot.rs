//! Positions on a level in whole units, 240 to a cell (`relief::UNITS_PER_CELL`),
//! and distances between them by whole-number square roots. See
//! `docs/context/shared/clearance.md`.
//!
//! Cell `(x, y)`'s middle is the spot `(x × 240, y × 240)`, as in `relief`, so a
//! cell covers 120 units either side of it. Spots on the Hall's levels use the
//! Hall's own unwrapped `x`, as its cells do (`hall::wrap_x` brings a cell round).

use serde::{Deserialize, Serialize};

use crate::relief::UNITS_PER_CELL;

/// Units across a cell.
pub const CELL_SPAN: i64 = UNITS_PER_CELL as i64;

/// Units from a cell's middle to its edge.
pub const HALF_SPAN: i64 = CELL_SPAN / 2;

/// Lengths that energy is worked out from are measured in this many parts of a
/// unit (`Spot::fine_distance`), so a short move's rounding never makes it
/// cheaper than the same way walked in one go.
pub const FINE: u64 = 64;

/// How near a cell's middle someone's middle must be to stand on what is
/// there (stairs, say): half a cell.
pub const UNDERFOOT: u64 = HALF_SPAN as u64;

/// A point on a level, in units: `x` east, `y` south.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Spot {
    pub x: i64,
    pub y: i64,
}

impl Spot {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    /// The middle of cell `(x, y)`.
    pub const fn middle_of((x, y): (i64, i64)) -> Self {
        Self::new(x * CELL_SPAN, y * CELL_SPAN)
    }

    /// The cell this is in. A spot on the line between two cells is in the one
    /// east (or south) of it.
    pub fn cell(self) -> (i64, i64) {
        (
            self.x.saturating_add(HALF_SPAN).div_euclid(CELL_SPAN),
            self.y.saturating_add(HALF_SPAN).div_euclid(CELL_SPAN),
        )
    }

    /// Whether someone whose middle is here stands on cell `cell`'s middle
    /// part: within `UNDERFOOT` of its middle (stairs, exits).
    pub fn stands_on(self, cell: (i64, i64)) -> bool {
        self.distance_squared(Self::middle_of(cell)) <= (UNDERFOOT as u128).pow(2)
    }

    /// This spot moved by `(dx, dy)` units, stopping at the furthest there can
    /// be: a client may name any spot.
    pub const fn offset(self, dx: i64, dy: i64) -> Self {
        Self::new(self.x.saturating_add(dx), self.y.saturating_add(dy))
    }

    /// The square of the distance to `other`, exactly (but for the furthest
    /// apart two spots can be, which is as much as fits).
    pub fn distance_squared(self, other: Self) -> u128 {
        let (dx, dy) = (self.x.abs_diff(other.x), self.y.abs_diff(other.y));
        let square = |apart: u64| u128::from(apart).pow(2);
        square(dx).saturating_add(square(dy))
    }

    /// The distance to `other`, rounded down to a whole unit.
    pub fn distance(self, other: Self) -> u64 {
        root(self.distance_squared(other))
    }

    /// The distance to `other` in `FINE` parts of a unit, rounded up.
    pub fn fine_distance(self, other: Self) -> u64 {
        let squared = self
            .distance_squared(other)
            .saturating_mul(u128::from(FINE * FINE));
        let whole = root(squared);
        whole.saturating_add(u64::from(u128::from(whole).pow(2) < squared))
    }

    /// The spot `numerator / denominator` of the way to `other` (rounded
    /// towards `self`'s side by truncating).
    pub fn towards(self, other: Self, numerator: i64, denominator: i64) -> Self {
        let part =
            |a: i64, b: i64| a + ((b - a) as i128 * numerator as i128 / denominator as i128) as i64;
        Self::new(part(self.x, other.x), part(self.y, other.y))
    }
}

/// The whole-number square root of `n`, rounded down: the same everywhere,
/// with no floats.
pub fn root(n: u128) -> u64 {
    n.isqrt() as u64
}

#[cfg(test)]
mod tests;
