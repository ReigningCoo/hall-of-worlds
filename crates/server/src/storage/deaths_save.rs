//! A character's deaths, for what Garrick Tailor says when they wake.

use serde::{Deserialize, Serialize};
use shared::protocol::Tutorial;

/// How often a character has woken in their bed after dying, and whether
/// Garrick has still to speak to them about the last time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeathsSave {
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub untold: bool,
}

impl DeathsSave {
    /// One more death: Garrick has something to say about the first few.
    pub fn died(&mut self) {
        self.count = self.count.saturating_add(1);
        self.untold = self.note().is_some();
    }

    /// What Garrick says to them after this many deaths (owner: he catches
    /// himself at the first, and after a couple more leaves them be). `None`
    /// before any, and from then on.
    pub fn note(self) -> Option<Tutorial> {
        match self.count {
            1 => Some(Tutorial::FirstDeath),
            2 => Some(Tutorial::SecondDeath),
            3 => Some(Tutorial::LaterDeath),
            _ => None,
        }
    }

    /// The note Garrick has still to give them.
    pub fn owed(self) -> Option<Tutorial> {
        self.note().filter(|_| self.untold)
    }
}

#[cfg(test)]
mod tests;
