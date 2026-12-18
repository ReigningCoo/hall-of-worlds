//! Buying a larger own room (companions plan PR 6; one at a time since
//! 2026-12-17): every character has one own room, the tier-1 room
//! (`OPEN_TIER`) until they buy a larger one for coins from Garrick or the
//! bar. Buying gives up the smaller room, its things moving into the new
//! one (the server's `gather.rs`); a smaller one is never bought. Its door
//! stands open for that character alone, and its bed, chests and wardrobe
//! are theirs, beds keeping companions.

use serde::{Deserialize, Serialize};

use super::{CORNER_TIER, OPEN_TIER};
use crate::mob::Occupation;

/// The own room a character has: the largest tier they bought, else
/// `OPEN_TIER`. Saved with the character, the same on every world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RoomTiers {
    /// A bit a tier bought (bit `tier`). Saves from before one room at a
    /// time may have several set: the highest is the room they have.
    bought: u8,
}

impl RoomTiers {
    /// The tier of the room the character has.
    pub fn current(self) -> u8 {
        (OPEN_TIER + 1..=CORNER_TIER)
            .rev()
            .find(|&tier| self.bought & (1 << tier) != 0)
            .unwrap_or(OPEN_TIER)
    }

    /// Whether the character's own room is the one of `tier`.
    pub fn has(self, tier: u8) -> bool {
        tier == self.current()
    }

    /// With the room of `tier` instead (the open one, or nothing past the
    /// largest, leaves it as it is).
    pub fn with(self, tier: u8) -> Self {
        match tier > OPEN_TIER && tier <= CORNER_TIER {
            true => Self { bought: 1 << tier },
            false => self,
        }
    }

    /// Whether the room of `tier` may be bought: one for sale larger than
    /// the room had.
    pub fn may_buy(self, tier: u8) -> bool {
        tier > self.current() && room_price(tier).is_some()
    }

    /// Nothing bought: saves leave it out.
    pub fn is_default(&self) -> bool {
        self.bought == 0
    }
}

/// The id of the name of the own room of `tier` (`tutorial.ftl`):
/// `inn-room-name-1` (Simple Room) to `-4` (Luxury Suite).
pub fn room_name_id(tier: u8) -> String {
    format!("inn-room-name-{tier}")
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
    /// Smaller than the room they have.
    Smaller,
    /// The buyer stands in their own room, which they would give up.
    StandingInRoom,
    /// Companions kept at the inn would have no bed or basket in the new
    /// room.
    NoBedFor,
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
            Self::Smaller => "inn-room-smaller",
            Self::StandingInRoom => "inn-room-standing-in",
            Self::NoBedFor => "inn-room-no-bed-for",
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
