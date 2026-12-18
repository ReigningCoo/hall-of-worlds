//! Companions kept in a character's own rooms (companions plan PR 5): the
//! furniture of those rooms (what each starts with and what they put down),
//! so the beds and pets' baskets keeping them can be counted
//! (`companion::Keeping`), and where each kept companion is seen: a pet in
//! its basket, a hireling on the floor beside its bed.

mod waiting;

pub use waiting::waiting_spots;

use super::own_room::{OwnRoom, own_room_at, own_rooms};
use super::{RoomTiers, UPSTAIRS};
use crate::dungeon::Level;
use crate::furniture::{Furniture, Piece, PlacedPiece, free_for_bench};

impl OwnRoom {
    /// The furniture it starts with (a bed, chests and a wardrobe by its
    /// tier).
    pub fn furniture(&self) -> Vec<Piece> {
        super::furnish::bedroom::bedroom(self.tier, self.rect, self.door)
    }
}

/// Every piece in the own rooms a character has: what those rooms start
/// with (the tiers they have, `RoomTiers`) and what they put down there
/// (`placed`).
pub fn own_furniture(tiers: RoomTiers, placed: &[PlacedPiece]) -> Vec<Piece> {
    let rooms = own_rooms().into_iter().filter(|room| tiers.has(room.tier));
    let mut pieces: Vec<Piece> = rooms.flat_map(|room| room.furniture()).collect();
    pieces.extend(placed.iter().map(|placed| placed.piece));
    pieces
}

/// Where companions kept in a character's own rooms are seen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeptSpots {
    /// One a hireling.
    pub beds: Vec<(i64, i64)>,
    /// One a pet.
    pub baskets: Vec<(i64, i64)>,
}

impl KeptSpots {
    /// A cell for each bed and basket among `pieces`, north to south then
    /// west to east: on its basket, or on a free floor cell of the room
    /// beside its bed, none taken twice (none when a bed has no free cell
    /// beside it); one next to the room's door first, as nobody waits there
    /// (`waiting_spots`), so the rest of the floor is left to wait on. `level` is upstairs as the character sees it, their own
    /// pieces on it.
    pub fn of(level: &Level, pieces: &[Piece]) -> Self {
        let mut beds: Vec<&Piece> = (pieces.iter())
            .filter(|piece| matches!(piece.furniture, Furniture::Bed { .. }))
            .collect();
        beds.sort_by_key(|piece| (piece.at.1, piece.at.0));
        let mut spots = Self::default();
        for piece in beds {
            let Furniture::Bed { bed } = piece.furniture else {
                continue;
            };
            if bed.is_for_pets() {
                spots.baskets.push(piece.at);
                continue;
            }
            let taken = spots.beds.clone();
            if let Some(cell) = beside(level, piece, &taken) {
                spots.beds.push(cell);
            }
        }
        spots
    }
}

/// A free floor cell of an own room beside `bed` and not in `taken`: one
/// next to that room's door first, then the first north to south, west to
/// east.
fn beside(level: &Level, bed: &Piece, taken: &[(i64, i64)]) -> Option<(i64, i64)> {
    let mut near: Vec<(i64, i64)> = (bed.cells())
        .flat_map(|(x, y)| [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)])
        .filter(|&cell| !bed.covers(cell))
        .filter(|&cell| own_room_at(UPSTAIRS, cell).is_some())
        .filter(|&cell| free_for_bench(level, cell) && !taken.contains(&cell))
        .collect();
    let doors: Vec<(i64, i64)> = own_rooms().iter().map(|room| room.door).collect();
    let by_door = |cell: (i64, i64)| doors.iter().any(|&door| waiting::touches(cell, door));
    near.sort_by_key(|&(x, y)| (!by_door((x, y)), y, x));
    near.first().copied()
}

#[cfg(test)]
mod tests;
