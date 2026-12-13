//! What a disarmed trap gives back (traps plan PR 2), left on the ground:
//! the device or trigger itself if it is an item (a spent snare too), an
//! arrow trap's arrows left. Pits, trapdoors and flaming traps give nothing.

use super::{SetTrap, TrapPiece};

/// One thing a disarmed trap gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    /// The piece, at the set trap's quality, with its coating if any is
    /// left.
    Piece(TrapPiece),
    /// Arrows, this many.
    Arrows(u8),
}

impl SetTrap {
    /// What disarming it gives back.
    pub fn given_back(&self) -> Vec<Back> {
        let mut back = Vec::new();
        if self.piece.is_item() {
            back.push(Back::Piece(self.piece));
        }
        if self.arrows > 0 {
            back.push(Back::Arrows(self.arrows));
        }
        back
    }
}
