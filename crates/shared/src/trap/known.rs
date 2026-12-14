//! `KnownTrap`: a trap as a player knows it (traps plan PR 5), told by the
//! server for their level (`ServerMessage::Traps`) for the client to draw.

use serde::{Deserialize, Serialize};

use super::{TrapAt, TrapPiece};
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
}

impl KnownTrap {
    /// Whether its kind is known.
    pub const fn is_identified(&self) -> bool {
        self.piece.is_some()
    }
}
