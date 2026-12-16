//! Buying larger own rooms (companions plan PR 6): every character has the
//! tier-1 room (`OPEN_TIER`); tiers 2 to `CORNER_TIER` are bought, each on
//! its own, for coins from Garrick or the bar. A bought tier's door opens
//! for that character alone (the server's own-room doors), and its bed,
//! chests and wardrobe are theirs, beds keeping companions.

use serde::{Deserialize, Serialize};

use super::{CORNER_TIER, OPEN_TIER};
use crate::mob::Occupation;

/// The own rooms' tiers a character has: `OPEN_TIER` always, and those
/// bought. Saved with the character, the same on every world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RoomTiers {
    /// A bit a tier bought (bit `tier`); tiers up to `OPEN_TIER` are had
    /// without one.
    bought: u8,
}

impl RoomTiers {
    /// Whether the character has the own room of `tier`.
    pub fn has(self, tier: u8) -> bool {
        match tier {
            0 => false,
            t if t <= OPEN_TIER => true,
            t if t <= CORNER_TIER => self.bought & (1 << t) != 0,
            _ => false,
        }
    }

    /// With `tier` bought too (nothing changes past the largest).
    pub fn with(self, tier: u8) -> Self {
        match tier > OPEN_TIER && tier <= CORNER_TIER {
            true => Self {
                bought: self.bought | (1 << tier),
            },
            false => self,
        }
    }

    /// Every tier had, smallest first.
    pub fn owned(self) -> impl Iterator<Item = u8> {
        (1..=CORNER_TIER).filter(move |&tier| self.has(tier))
    }

    /// Nothing bought: saves leave it out.
    pub fn is_default(&self) -> bool {
        self.bought == 0
    }
}

/// What the own room of `tier` costs, in copper: `None` for the one every
/// character has, or past the largest. Claude's first guesses (a full
/// tankard of ale is about a silver): 50 silver, 2 gold and 5 gold.
pub fn room_price(tier: u8) -> Option<u64> {
    match tier {
        2 => Some(5_000),
        3 => Some(20_000),
        4 => Some(50_000),
        _ => None,
    }
}

/// Every tier that can be bought, smallest first.
pub fn tiers_for_sale() -> impl Iterator<Item = u8> {
    (1..=CORNER_TIER).filter(|&tier| room_price(tier).is_some())
}

/// Why buying a room was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomRefusal {
    /// Already theirs.
    Had,
    /// No such tier for sale.
    NotForSale,
    /// Nobody who sells rooms within reach.
    NobodyHere,
    /// Not enough coins carried.
    TooDear,
    /// No room for the change.
    NoRoomForChange,
}

impl RoomRefusal {
    /// Its message's id (`tutorial.ftl`).
    pub fn message(self) -> &'static str {
        match self {
            Self::Had => "inn-room-had",
            Self::NotForSale => "inn-room-not-for-sale",
            Self::NobodyHere => "inn-room-nobody",
            Self::TooDear => "inn-room-too-dear",
            Self::NoRoomForChange => "inn-room-no-change",
        }
    }
}

/// Whether the inn's folk of `occupation` sell rooms: Garrick and the
/// barkeeps.
pub fn sells_rooms(occupation: Occupation) -> bool {
    matches!(occupation, Occupation::Innkeeper | Occupation::Barkeep)
}

#[cfg(test)]
mod tests;
