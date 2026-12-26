//! Flyers that walk as well (a dragon, dragons plan): on the ground most of the time, up
//! for a few seconds at once, and always down again where they can stand, so nobody needs
//! a bow to win. First guesses; what one does from the air is still to come.

use super::{Aloft, Flight};
use crate::creature::CreatureKind;

/// The longest it stays up over ground it can land on, in ticks (5 s).
const UP_TICKS: u64 = 100;
/// How long it walks before it takes off again as it goes: after someone (8 s), and
/// otherwise (20 s).
const CHASING_TICKS: u64 = 160;
const CALM_TICKS: u64 = 400;

/// Whether a flying kind walks unless it has a reason to fly.
pub fn walks_too(kind: CreatureKind) -> bool {
    kind == CreatureKind::Dragon
}

impl Flight {
    /// Its height next, for a flyer that walks too: `Flight::next` for the rest.
    pub fn next_walking(self, now: Aloft) -> Flight {
        let up = match now.fighting {
            true => Flight::Low,
            false => Flight::High,
        };
        if !now.can_land {
            return up;
        }
        if self != Flight::Landed {
            return match now.since < UP_TICKS {
                true => up,
                false => Flight::Landed,
            };
        }
        let walks = match now.fighting {
            true => CHASING_TICKS,
            false => CALM_TICKS,
        };
        match now.moved && now.since >= walks {
            true => up,
            false => Flight::Landed,
        }
    }
}

#[cfg(test)]
mod tests;
