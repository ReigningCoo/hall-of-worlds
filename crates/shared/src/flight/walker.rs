//! Flyers that walk as well (a dragon or a wyvern, dragons plan): on the ground most of the time, up
//! for a few seconds at once, and always down again where they can stand, so nobody needs
//! a bow to win. In a fight each time up is a swoop: high first, drawing off (and readier
//! to breathe), then a dive low at whoever it fights (the server's `entities/swoop.rs`).
//! First guesses.

use super::{Aloft, Flight};
use crate::creature::CreatureKind;

/// The longest it stays up over ground it can land on, in ticks (5 s).
const UP_TICKS: u64 = 100;
/// How much of that, in a fight, it is high before it dives (2.5 s).
const HIGH_TICKS: u64 = 50;
/// How long it walks before it takes off again: in a fight (10 s), moving or not, and
/// otherwise, as it goes (20 s).
const CHASING_TICKS: u64 = 200;
const CALM_TICKS: u64 = 400;

/// Whether a flying kind walks unless it has a reason to fly.
pub fn walks_too(kind: CreatureKind) -> bool {
    matches!(kind, CreatureKind::Dragon | CreatureKind::Wyvern)
}

impl Flight {
    /// Its height next, for a flyer that walks too: `Flight::next` for the rest.
    pub fn next_walking(self, now: Aloft) -> Flight {
        let up = match now.fighting && self != Flight::Landed && now.since >= HIGH_TICKS {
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
        match (now.moved || now.fighting) && now.since >= walks {
            true => up,
            false => Flight::Landed,
        }
    }
}

#[cfg(test)]
mod tests;
