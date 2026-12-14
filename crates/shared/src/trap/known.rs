//! `KnownTrap`: a trap as a player knows it (traps plan PR 5), told by the
//! server for their level (`ServerMessage::Traps`) for the client to draw.

use serde::{Deserialize, Serialize};

use super::{PartKind, PartState, SafetyKind, TrapAt, TrapPiece};
use crate::id::Id;

/// A trap the player knows: found (`piece` `None`, a trap of unknown kind:
/// Search's "trap here") or identified, at the player's level's cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownTrap {
    pub id: Id,
    pub at: TrapAt,
    pub piece: Option<TrapPiece>,
    /// Not hidden: seen by all in sight (caltrops, a sprung pit), drawn as
    /// itself rather than as an overlay.
    pub seen: bool,
    /// Its safety, once found (Detect Traps, traps plan PR 6): what it is
    /// and its cell on the player's level.
    pub safety: Option<KnownSafety>,
    /// Set by this player (traps plan PR 7): one a new trap may be linked
    /// after (`TrapAsk::Set`'s `after`).
    pub own: bool,
}

/// A trap's safety as a player knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownSafety {
    pub kind: SafetyKind,
    pub at: (i32, i32),
    /// A puzzle's parts, how many (Detect Traps or identified; trap puzzles
    /// plan); 0 for other safeties and in older saves.
    #[serde(default)]
    pub parts: u8,
}

/// A puzzle's part as a player knows it, seen on their level: a lever or
/// wheel in `wall` stood at from `cell`, or a floor stone at `cell`; its
/// state; and the trap it works once Detect Traps near it has told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownPart {
    pub kind: PartKind,
    pub cell: (i32, i32),
    pub wall: Option<(i32, i32)>,
    pub now: PartState,
    pub trap: Option<Id>,
}

impl KnownTrap {
    /// Whether its kind is known.
    pub const fn is_identified(&self) -> bool {
        self.piece.is_some()
    }
}
