//! Where the fires of hearths and fireplaces burn, and whom: anyone standing
//! in a lit one is harmed every second, and found routes go round it (owner,
//! 2026-12-24). It can still be walked onto. Whether one is lit is kept by the
//! server (`BenchTools::is_lit`, `Fireside::is_lit`) and told to clients.

use super::{Furniture, Piece};
use crate::trap::BURN_HARM;
use crate::vitals::Points;

/// A second of standing in a lit fire, past armour: as a flaming trap's.
pub const FIRE_HARM: Points = Points(BURN_HARM);

impl Piece {
    /// The cells its fire fills while it is lit: all of a hearth, forge,
    /// furnace or kiln (`Craft::is_fired`), and a fireplace's one cell with
    /// the fire (not its log basket's or an inglenook's settles'). None for
    /// anything else.
    pub fn fire_cells(&self) -> impl Iterator<Item = (i64, i64)> + use<> {
        let (skip, take) = match self.furniture {
            Furniture::CraftingBench { craft } if craft.is_fired() => (0, usize::MAX),
            Furniture::Fireplace { fireplace } => (usize::from(fireplace.fire_cell()), 1),
            _ => (0, 0),
        };
        self.cells().skip(skip).take(take)
    }

    /// Whether it can hold a fire that burns whoever stands in it.
    pub fn has_fire(&self) -> bool {
        self.fire_cells().next().is_some()
    }
}

#[cfg(test)]
mod tests;
