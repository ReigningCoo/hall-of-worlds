//! What dev tools do with traps (the debug menu's Show All Traps and Set Trap
//! Here, traps plan PR 11; Show Puzzle Parts, trap puzzles plan PR 4).

use serde::{Deserialize, Serialize};

use crate::trap::TrapPiece;

/// What `ClientMessage::DevTraps` does; answered by the traps the player
/// knows changing (`ServerMessage::Traps`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DevTraps {
    /// The player learns every trap on their level: its kind and its safety.
    ShowAll,
    /// The player is told every puzzle part on their level, seen or not,
    /// until they leave it, and learns all of each part's trap.
    ShowParts,
    /// A trap put under the player as the generators would (theirs to meet),
    /// known to them, with a safety on a wall near if asked.
    SetHere {
        piece: TrapPiece,
        safety: Option<DevSafety>,
    },
}

/// A safety Set Trap Here gives its trap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DevSafety {
    Lever,
    Hole,
    HeatCatch,
    /// A lock whose key nobody has.
    Lock,
}

impl DevSafety {
    pub const ALL: [Self; 4] = [Self::Lever, Self::Hole, Self::HeatCatch, Self::Lock];

    /// As the debug menu's dropdown shows it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Lever => "Lever",
            Self::Hole => "Hole",
            Self::HeatCatch => "Heat Catch",
            Self::Lock => "Lock",
        }
    }
}
