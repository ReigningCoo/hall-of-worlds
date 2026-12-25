//! Taking up road that leads nowhere: a new side road given up as nothing fits
//! on it (`corner.rs`) may already have been made longer for a plot, and that
//! stretch is no road's.
//!
//! Done last of all, so whatever else the town has lands where it always has
//! and saved towns only lose the stretch: both can be walked on.

use super::Town;
use crate::dungeon::Cell;

impl Town {
    /// Turns what is left of the side roads given up back into bare ground:
    /// what is still on the level, and hasn't been built over since (a wall
    /// or its gate).
    pub(super) fn clear_stray_road(&mut self) {
        for (x, y) in std::mem::take(&mut self.stray) {
            if self.level.contains(x, y) && self.level.cell(x, y).is_road() {
                self.level.set(x, y, Cell::Ground);
            }
        }
    }
}
