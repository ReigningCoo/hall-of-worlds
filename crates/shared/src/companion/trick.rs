//! Tricks a pet can be trained in (companions plan PR 9, `training`).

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

    /// Its name in menus and panels.
    pub fn name(self) -> &'static str {
        match self {
            Self::FetchCoins => "Fetch coins",
            Self::Scout => "Scout",
            Self::Search => "Search and track",
            Self::GuardSpot => "Guard spot",
        }
    }

    /// What it does, for tips.
    pub fn tip(self) -> &'static str {
        match self {
            Self::FetchCoins => "Picks up coins it sees and brings them to you",
            Self::Scout => "Ranges ahead the way you face and comes back to tell what it saw",
            Self::Search => "Sniffs out traps, secret doors and creatures out of sight",
            Self::GuardSpot => "Stays here and fights whatever comes near",
        }
    }

    /// What learning it is, after "learning to": "fetch coins".
    pub fn doing(self) -> &'static str {
        match self {
            Self::FetchCoins => "fetch coins",
            Self::Scout => "scout",
            Self::Search => "search and track",
            Self::GuardSpot => "guard a spot",
        }
    }
}
