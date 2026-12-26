//! An inscription's life: what waiting and use take from its material.

use serde::{Deserialize, Serialize};

use super::Strain;

/// The life left in an inscription, in real seconds. Gone at 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Life(u64);

impl Life {
    pub(super) fn new(seconds: u64) -> Self {
        Self(seconds)
    }

    pub fn seconds(self) -> u64 {
        self.0
    }

    pub fn is_over(self) -> bool {
        self.0 == 0
    }

    /// Time goes by.
    pub fn age(&mut self, seconds: u64) {
        self.0 = self.0.saturating_sub(seconds);
    }

    /// It works once, if it has any life left: the last use may cost more
    /// than there is, and is its end. Whether it worked.
    pub fn work(&mut self, strain: Strain) -> bool {
        if self.is_over() {
            return false;
        }
        self.age(strain.seconds());
        true
    }

    /// How many more times it would work, one straight after another.
    pub fn uses(self, strain: Strain) -> u64 {
        self.0.div_ceil(strain.seconds().max(1))
    }
}
