//! Which copy of the planet a mob's cells are counted on. A live area counts
//! on from its player's own cell, past the planet's seam if need be, so the
//! same block can lie a whole turn away in another's numbers.

use shared::spot::{CELL_SPAN, Spot};
use shared::wilderness::{BLOCK_SIZE, BlockPos};

use super::super::Mob;

/// How many cells along from `0..width`, round a planet `width` round,
/// `block` lies on the copy nearest cell `x`.
pub(super) fn shift_of(block: BlockPos, x: i64, width: i64) -> i64 {
    (x - block.x * BLOCK_SIZE + width / 2).div_euclid(width) * width
}

impl Mob {
    /// Counts it, standing in `block`, on the copy of the planet nearest
    /// cell `x`: where it stands, lives and is making for.
    pub(super) fn turn_to(&mut self, block: BlockPos, x: i64, width: i64) {
        let from = self.position.0.div_euclid(width) * width;
        let shift = shift_of(block, x, width) - from;
        if shift == 0 {
            return;
        }
        let spot = |spot: Spot| spot.offset(shift * CELL_SPAN, 0);
        self.place(spot(self.spot));
        self.home.0 += shift;
        self.doing.shift(shift);
        self.pacing = Default::default();
        self.passed_over = self.passed_over.map(|(at, until)| (spot(at), until));
        if let Some(guard) = &mut self.guard {
            guard.shift(shift);
        }
        if let Some(wings) = &mut self.wings {
            wings.shift(shift);
        }
    }
}

#[cfg(test)]
mod tests;
