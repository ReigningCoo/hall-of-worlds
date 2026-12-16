//! Tricks a pet can be trained in (companions plan PR 9 trains them).

use serde::{Deserialize, Serialize};

/// A trick a pet has learned. Hirelings have none: they have scripts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Trick {
    /// Picks up coins in sight and brings them to its owner.
    FetchCoins,
    /// Ranges ahead, comes back, and marks what it found.
    Scout,
    /// Finds hidden things and trails by its nose.
    Search,
    /// Guards a spot it is left at.
    GuardSpot,
}

impl Trick {
    /// Every trick.
    pub const ALL: [Self; 4] = [Self::FetchCoins, Self::Scout, Self::Search, Self::GuardSpot];
}
