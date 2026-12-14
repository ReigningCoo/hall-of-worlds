//! What a client asks of traps (traps plan PR 4): working a safety by hand.
//! Heat catches are worked by fire (a Fire spell), sky safeties by
//! themselves, never asked.

use serde::{Deserialize, Serialize};

/// A client's ask about traps (`ClientMessage::Trap`), in turn with the
/// player's steps; not answered (the client's PR 7 shows it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrapAsk {
    /// Work the safety at `at` on the player's level, within their reach.
    Work { at: (i32, i32), by: ByHand },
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
}
