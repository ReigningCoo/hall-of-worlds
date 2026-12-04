//! `Tint`: what a dye is, a colour and whether it is fixed.

use serde::{Deserialize, Serialize};

use super::colour_name;
use crate::herb::Rgb;

/// A dye's colour (red, green and blue, 0 to 255) and whether it is fixed in
/// the fibre: made with Alum, or from dyestuffs wanting no mordant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Tint {
    pub colour: Rgb,
    pub fixed: bool,
}

impl Tint {
    /// "Indigo Dye", or "Unfixed Indigo Dye".
    pub fn name(&self) -> String {
        let colour = colour_name(self.colour);
        match self.fixed {
            true => format!("{colour} Dye"),
            false => format!("Unfixed {colour} Dye"),
        }
    }

    /// `self` (`ml` of it) and `other` (`other_ml`) poured together: each
    /// colour channel averaged by the millilitre, rounded to the nearest
    /// (halves up); fixed only if both were. With no millilitres at all,
    /// `self` unchanged.
    pub fn blend(self, ml: u32, other: Tint, other_ml: u32) -> Tint {
        let total = u64::from(ml) + u64::from(other_ml);
        if total == 0 {
            return self;
        }
        let mix = |a: u8, b: u8| {
            let sum = u64::from(a) * u64::from(ml) + u64::from(b) * u64::from(other_ml);
            ((sum * 2 + total) / (total * 2)) as u8
        };
        let (Rgb(r, g, b), Rgb(r2, g2, b2)) = (self.colour, other.colour);
        Tint {
            colour: Rgb(mix(r, r2), mix(g, g2), mix(b, b2)),
            fixed: self.fixed && other.fixed,
        }
    }
}
