//! How a companion behaves towards its owner and their fights.

use serde::{Deserialize, Serialize};

/// A companion's stance, given from the FAB menu or the Companions panel.
/// Pets and hirelings alike; how a hireling fights within it is its script's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stance {
    /// Keeps to its owner, fighting as its instinct or script says.
    #[default]
    Follow,
    /// Stays where it is until told otherwise.
    Stay,
    /// Fights only what attacks its owner.
    GuardMe,
    /// Attacks its owner's target.
    Assist,
    /// Fights whatever it would by itself.
    Free,
    /// Never fights: flees from harm.
    Passive,
}

impl Stance {
    /// Every stance, in the order menus list them.
    pub const ALL: [Self; 6] = [
        Self::Follow,
        Self::Stay,
        Self::GuardMe,
        Self::Assist,
        Self::Free,
        Self::Passive,
    ];

    /// Whether it goes after its owner as they move.
    pub fn follows(self) -> bool {
        !matches!(self, Self::Stay)
    }
}
