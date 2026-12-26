//! Characters' own traps (traps plan PR 6, `Ability::SetTrap`): set from
//! what they carry, at their skill's quality, catching only mobs and animals
//! (`SetTrap::catches_players`). Each character keeps at most
//! `MOST_OWN_TRAPS` set, each going after `OWN_TRAP_SECONDS` of real time.
//! One may be linked after another of theirs, so it goes off in its
//! sequence. Limits are Claude's first guesses (plan).

use serde::{Deserialize, Serialize};

use super::{LinkRefused, Links, SetTrap, Setter, TrapAt, TrapPiece, sequence};
use crate::id::Id;
use crate::item::Quality;

/// The most traps one character has set at once.
pub const MOST_OWN_TRAPS: usize = 10;
/// How long a character's trap stays set: two real days, in seconds.
pub const OWN_TRAP_SECONDS: u64 = 2 * 24 * 60 * 60;
/// Traps › Setting practised by a trap set, and Traps › Disarming by one
/// disarmed (half for a try that fails).
pub const SET_PRACTICE: u32 = 48;
pub const DISARM_PRACTICE: u32 = 48;

/// A trap set: what its setter is told of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrapLaid {
    /// The quality it was set at.
    pub quality: Quality,
    /// How many of their arrows went into it: an arrow trap's, else 0.
    pub arrows: u8,
}

/// Why a trap can't be set there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetRefused {
    /// Not a trap or trigger item carried.
    NotCarried,
    /// That piece isn't set that way (`Device::mounts`), or nothing there to
    /// set it on.
    WrongPlace,
    /// Out of their reach.
    TooFar,
    /// Another trap is there already.
    Taken,
    /// Never in The Way Inn or a town, nor (yet) in the open wilderness.
    NotHere,
    /// They have `MOST_OWN_TRAPS` set already.
    TooMany,
    /// The trap to link after isn't one of theirs here.
    NotYours,
    /// The link can't be made.
    Link(LinkRefused),
    /// They carry no arrows to load an arrow trap with.
    NoArrows,
}

impl SetTrap {
    /// `piece` set by character `who` at `at` and `quality`, at `now`
    /// (real seconds): going after `OWN_TRAP_SECONDS`.
    pub fn own(id: Id, piece: TrapPiece, at: TrapAt, quality: Quality, who: Id, now: u64) -> Self {
        let mut trap = Self::new(id, piece, at, quality, Setter::Character(who));
        trap.expires = Some(now + OWN_TRAP_SECONDS);
        trap
    }

    /// Whether it has gone by `now` (real seconds): a character's, set long
    /// enough ago.
    pub fn is_expired(&self, now: u64) -> bool {
        self.expires.is_some_and(|expires| expires <= now)
    }
}

/// Whether a trap `id` set at `at` may be linked after `after`, among the
/// level's traps `all`: `Links::may_add` against the sequence `after` begins.
pub fn link_after(
    after: &SetTrap,
    (at, id): ((i32, i32), Id),
    all: &[SetTrap],
) -> Result<(), LinkRefused> {
    let next_of = |of: Id| all.iter().find(|t| t.id == of).map(|t| &t.links);
    let now: Vec<Vec<Id>> = sequence(after.id, next_of);
    let links: &Links = &after.links;
    links.may_add(after.at.cell(), at, id, &now, 1)
}

#[cfg(test)]
mod tests;
