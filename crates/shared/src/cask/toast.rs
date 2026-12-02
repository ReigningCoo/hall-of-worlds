//! Toasting (woodwork plan PR 2, owner 2026-12-01): a cask's inside charred
//! over a fire as its staves are bent (Woodwork's Mallet at a fire), so what
//! ages sealed in it ages faster. Claude's first guesses: a tenth faster a
//! level.

use serde::{Deserialize, Serialize};

/// How far a cask's inside was toasted. Casks from before toasting, and
/// every cask not made by Woodwork, are untoasted.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum Toast {
    #[default]
    Untoasted,
    Light,
    Medium,
    Heavy,
    // New levels go at the end: messages carry one by its place.
}

impl Toast {
    pub const ALL: [Toast; 4] = [Self::Untoasted, Self::Light, Self::Medium, Self::Heavy];

    /// "Light", "Medium", "Heavy"; none when untoasted.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::Untoasted => None,
            Self::Light => Some("Light"),
            Self::Medium => Some("Medium"),
            Self::Heavy => Some("Heavy"),
        }
    }

    /// How fast a sealed drink ages in it, in percent of an untoasted
    /// cask's: 100, 110, 120, 130.
    pub fn ageing_percent(self) -> u64 {
        100 + 10 * self as u64
    }
}
