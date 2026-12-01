//! How loud a weapon's blows are (blunt weapons plan PR 7): a cosh or a sap
//! near silent, wood quiet, metal ordinary, a whip's crack loud.

use serde::{Deserialize, Serialize};

/// How loud a weapon's blows are (`combat::Weapon::loudness`, worked out for
/// blunt weapons by `BluntForm::loudness`; blades and bare hands Ordinary).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Loudness {
    /// Lead in leather, a weight on a rope: heard only right beside it.
    Silent,
    /// Wood, bone, leather.
    Quiet,
    /// Metal, and a fight's usual commotion (`Source::Blow`'s cells).
    Ordinary,
    /// A whip's crack.
    Loud,
}

impl Loudness {
    /// How far a blow this loud is heard in the open by normal hearing, in
    /// cells (first guesses, Claude's, to check in play).
    pub const fn blow_cells(self) -> u32 {
        match self {
            Self::Silent => 1,
            Self::Quiet => 4,
            Self::Ordinary => super::Source::Blow.cells(),
            Self::Loud => 16,
        }
    }
}
