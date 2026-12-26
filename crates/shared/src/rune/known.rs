//! The runes a character knows, worked out from their skills (`learning.rs`).

use serde::{Deserialize, Serialize};

use crate::hall::{GateCode, RUNES};

/// Which of `RUNES` are known: a bit each, the first the lowest. None at first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownRunes(u32);

impl KnownRunes {
    pub fn knows(self, rune: u8) -> bool {
        self.0 & bit(rune) != 0
    }

    /// The runes known, in `RUNES`' order.
    pub fn iter(self) -> impl Iterator<Item = u8> {
        (0..RUNES.len() as u8).filter(move |&rune| self.knows(rune))
    }

    /// The first rune of a gate's code that isn't known yet: what crossing it
    /// as it recovers teaches (owner). `None` if all of them are known.
    pub fn first_unknown(self, code: GateCode) -> Option<u8> {
        code.0.into_iter().find(|&rune| !self.knows(rune))
    }

    pub fn learn(&mut self, rune: u8) {
        self.0 |= bit(rune);
    }

    /// Whether one rune of an address can be changed to another: both must be
    /// known (owner).
    pub fn can_change(self, from: u8, to: u8) -> bool {
        self.knows(from) && self.knows(to)
    }
}

/// None for what isn't a rune.
fn bit(rune: u8) -> u32 {
    1u32.checked_shl(rune.into()).unwrap_or(0)
}
