//! Furniture players put down in their own rooms (woodwork plan PR 6, owner
//! 2026-12-01): where a piece carried as an item may go, which the client's
//! ghost shows and the server checks by. Only in the room the player is in,
//! a shape furnishing could make, on free floor (or on a table, for candles
//! and spirit racks), never cutting anything off from the room's door.

use super::{own_room_at, own_rooms};
use crate::dungeon::Level;
use crate::furniture::place::reach::Reach;
use crate::furniture::{Piece, free_for_bench};

/// Why a piece may not go where it was put.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PlaceRefused {
    /// Not wholly in the own room the player is in.
    NotYourRoom,
    /// Not a shape furnishing could make (a table facing west, say).
    BadShape,
    /// On a wall, a door or another piece.
    NotFree,
    /// Candles or a spirit rack with no table, barrel or counter under them,
    /// or something already standing there.
    NothingUnder,
    /// It would cut part of the room off from its door.
    CutsOff,
}

impl PlaceRefused {
    /// What the player is told.
    pub fn words(self) -> &'static str {
        match self {
            Self::NotYourRoom => "Furniture can only go in your own room.",
            Self::BadShape => "It can't stand that way round.",
            Self::NotFree => "There is something in the way.",
            Self::NothingUnder => "It needs a table under it.",
            Self::CutsOff => "It would block the way through the room.",
        }
    }
}

/// Whether `piece` may be put down on `level` (floor `index` of the inn) by
/// someone in their own room of `tier`.
pub fn may_place(level: &Level, index: u32, tier: u8, piece: &Piece) -> Result<(), PlaceRefused> {
    let mine = |cell| own_room_at(index, cell) == Some(tier);
    if !piece.cells().all(mine) {
        return Err(PlaceRefused::NotYourRoom);
    }
    if !piece.is_well_made() {
        return Err(PlaceRefused::BadShape);
    }
    if piece.furniture.stands_on_furniture() {
        let taken = piece
            .cells()
            .any(|(x, y)| level.furniture_on_top_at(x, y).is_some());
        return match level.can_stand_on_furniture(piece) && !taken {
            true => Ok(()),
            false => Err(PlaceRefused::NothingUnder),
        };
    }
    if !piece.cells().all(|cell| free_for_bench(level, cell)) {
        return Err(PlaceRefused::NotFree);
    }
    let Some(room) = own_rooms().into_iter().find(|room| room.tier == tier) else {
        return Err(PlaceRefused::NotYourRoom);
    };
    let cells: Vec<(i64, i64)> = piece.cells().collect();
    match Reach::new(level, vec![room.door]).take(&cells) {
        true => Ok(()),
        false => Err(PlaceRefused::CutsOff),
    }
}
