//! The Strength a shield asks for, by its weight (`shared::requirement`), as
//! armour asks by its: below it, its block counts for less.

use super::ShieldForm;
use crate::creature::Size;

/// Strength asked of a weightless shield...
const BASE_NEED: u32 = 40;
/// ...and how much more for each kg: a 4 kg round shield asks the median
/// 100, a 1.5 kg buckler about 62, a 7 kg pavise about 145. First guess.
const NEED_PER_KG: u32 = 15;

impl ShieldForm {
    /// The Strength it asks of whoever holds it, made at this size.
    pub fn strength_asked(&self, size: Size) -> u16 {
        let need = BASE_NEED + self.grams_at(size) * NEED_PER_KG / 1000;
        need.min(u32::from(u16::MAX)) as u16
    }
}
