//! What a client asks of traps (traps plan PR 4): working a safety by hand.
//! Heat catches are worked by fire (a Fire spell), sky safeties by
//! themselves, never asked. Disarming a known trap and setting one carried
//! (PR 6, `Ability::DisarmTrap`, `Ability::SetTrap`).

use serde::{Deserialize, Serialize};

use super::TrapAt;
use crate::id::Id;

/// A client's ask about traps (`ClientMessage::Trap`), in turn with the
/// player's steps; not answered (the client's PR 7 shows it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrapAsk {
    /// Work the safety at `at` on the player's level, within their reach.
    Work { at: (i32, i32), by: ByHand },
    /// Disarm known trap `trap`, within their reach (`Ability::DisarmTrap`).
    Disarm { trap: Id },
    /// Set the trap or trigger `item` carried at `at` on the player's level,
    /// within their reach, perhaps set off by their own trap `after` once
    /// that goes off (`Ability::SetTrap`).
    Set {
        item: Id,
        at: TrapAt,
        after: Option<Id>,
    },
}

/// How a safety is worked by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ByHand {
    /// Pull a lever.
    Pull,
    /// Turn a lock with its key, carried.
    Turn,
    /// Push something held (a stick, a dagger, an arrow) into a hole.
    Push,
    /// Flip a puzzle's part (a lever, a wheel, a floor stone) at `at`
    /// (trap puzzles plan; the server's PR 3).
    Flip,
}
