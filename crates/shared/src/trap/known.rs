//! `KnownTrap`: a trap as a player knows it (traps plan PR 5), told by the
//! server for their level (`ServerMessage::Traps`) for the client to draw.

use serde::{Deserialize, Serialize};

use super::{SafetyKind, TrapAt, TrapPiece};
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
}

impl KnownTrap {
    /// Whether its kind is known.
    pub const fn is_identified(&self) -> bool {
        self.piece.is_some()
    }
}
