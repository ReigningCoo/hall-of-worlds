//! The Strength a bow or crossbow asks, by its draw (`shared::requirement`).

use super::{Construction, RangedForm};
use crate::creature::Size;

/// Strength asked with no draw at all...
const STRENGTH_AT_NOTHING: u32 = 60;
/// ...and for each kgf of draw, in thirds: 30 kgf asks the median 100, a war
/// longbow's 70 asks 153. First guesses.
const STRENGTH_THIRDS_PER_KGF: u32 = 4;
/// Metal bows ask this much of what their draw would, in percent (owner:
/// much more Strength).
pub const STRENGTH_METAL_PERCENT: u32 = 150;

impl RangedForm {
    /// The Strength it asks of its user made at this size: a bow's by its
    /// draw, a metal one's half again, a crossbow's by its draw eased by its
    /// spanning (`Spanning::advantage`). `None` for what doesn't draw.
    pub fn strength_asked(&self, size: Size) -> Option<u16> {
        if !self.family().draws() {
            return None;
        }
        let advantage = self.spanning.map_or(1, |spanning| spanning.advantage());
        let draw = u32::from(self.draw_at(size)) / u32::from(advantage.max(1));
        let need = STRENGTH_AT_NOTHING + draw * STRENGTH_THIRDS_PER_KGF / 3;
        let need = match (self.spanning, self.construction()) {
            (None, Some(Construction::Metal)) => need * STRENGTH_METAL_PERCENT / 100,
            _ => need,
        };
        Some(need.min(u32::from(u16::MAX)) as u16)
    }
}
