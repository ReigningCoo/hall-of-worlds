//! Strain: how much one use of an inscription takes out of its material.

use super::Reading;
use super::backing::TWO_DAYS;

/// How hard one use is on the material: runes ÷ 3 × sets (Claude), kept in
/// thirds so that it stays a whole number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Strain(u32);

impl Strain {
    /// The life one use costs, in real seconds: 2 days for each whole strain.
    pub fn seconds(self) -> u64 {
        u64::from(self.0) * TWO_DAYS / 3
    }
}

impl Reading {
    pub fn strain(&self) -> Strain {
        Strain(self.runes() * u32::from(self.sets))
    }
}
