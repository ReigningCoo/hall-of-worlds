//! A character's own bed at The Way Inn: the widest in the own room they have,
//! where they wake after dying (endgame plan). They stand on the floor beside
//! it, where they get up to; only their client draws them in it.

use super::own_room::{own_room_at, own_rooms};
use super::{RoomTiers, UPSTAIRS, level};
use crate::door::Side;
use crate::furniture::{Bed, Furniture, Piece, PlacedPiece, free_for_bench};

/// The character's own bed in the own room of `tier`: the widest there, the
/// first of those as wide.
fn bed_in(tier: u8) -> Option<Piece> {
    let room = own_rooms().into_iter().find(|room| room.tier == tier)?;
    let mut widest: Option<(u8, Piece)> = None;
    for piece in room.furniture() {
        if let Furniture::Bed { bed } = piece.furniture
            && Bed::PEOPLE.contains(&bed)
            && widest.is_none_or(|(width, _)| bed.width() > width)
        {
            widest = Some((bed.width(), piece));
        }
    }
    widest.map(|(_, piece)| piece)
}

/// The own bed someone at `cell` on floor `index` has got up from: that of
/// the own room the cell is in, if it is in one and beside the bed.
pub fn own_bed_by(index: u32, cell: (i64, i64)) -> Option<Piece> {
    let bed = bed_in(own_room_at(index, cell)?)?;
    beside(&bed).any(|near| near == cell).then_some(bed)
}

/// The cell upstairs someone with these rooms wakes at, beside their bed: at
/// its side rather than its foot, with nothing of the room's or of theirs
/// (`placed`) on it, where there is one, and never in a fire if any other is
/// left. They can stand among furniture, so a
/// room full of it still has a cell.
pub fn waking_cell(tiers: RoomTiers, placed: &[PlacedPiece]) -> Option<(i64, i64)> {
    let bed = bed_in(tiers.current())?;
    let up = level(UPSTAIRS)?.level;
    let free = |cell| free_for_bench(&up, cell) && !placed.iter().any(|one| one.piece.covers(cell));
    let fire = |(x, y): (i64, i64)| {
        let mut theirs = placed.iter().flat_map(|one| one.piece.fire_cells());
        up.has_fireplace_at(x, y) || theirs.any(|cell| cell == (x, y))
    };
    beside(&bed)
        .filter(|&(x, y)| own_room_at(UPSTAIRS, (x, y)).is_some() && up.is_walkable(x, y))
        .min_by_key(|&(x, y)| (fire((x, y)), !free((x, y)), at_an_end(&bed, (x, y)), y, x))
}

/// The cells next to a bed, not diagonally.
fn beside(bed: &Piece) -> impl Iterator<Item = (i64, i64)> {
    let bed = *bed;
    bed.cells()
        .collect::<Vec<_>>()
        .into_iter()
        .flat_map(|(x, y)| [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)])
        .filter(move |&cell| !bed.covers(cell))
}

/// Whether a cell beside a bed is past its head or foot rather than at a side.
fn at_an_end(bed: &Piece, (x, y): (i64, i64)) -> bool {
    match bed.facing {
        Side::North | Side::South => !bed.cells().any(|(_, row)| row == y),
        Side::East | Side::West => !bed.cells().any(|(column, _)| column == x),
    }
}

#[cfg(test)]
mod tests;
