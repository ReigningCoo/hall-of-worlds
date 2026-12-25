//! Where companions waiting at The Way Inn stand (companions' home plan
//! PR 1): with their owner in the Hall or the inn, everyone with them waits
//! in their own rooms, needing no bed. Any free floor cell of a room the
//! character has will do, so this holds however the rooms are laid out.

use std::collections::BTreeSet;

use super::super::RoomTiers;
use super::super::own_room::own_rooms;
use crate::dungeon::Level;
use crate::furniture::{Holder, free_for_bench};

/// Up to `count` cells for waiting companions in the own rooms a character
/// has (`tiers`), none in `taken` and none just inside a room's door (so
/// the way in stays clear), spread out: cells not beside another one chosen
/// first, then the rest, each pass north to south then west to east. Those
/// in front of a chest, wardrobe, bench or the like, where its user stands,
/// are taken only when there are no others.
/// `level` is upstairs as the character sees it, their own pieces on it.
pub fn waiting_spots(
    level: &Level,
    tiers: RoomTiers,
    taken: &[(i64, i64)],
    count: usize,
) -> Vec<(i64, i64)> {
    let mut free: Vec<(i64, i64)> = Vec::new();
    for room in own_rooms().into_iter().filter(|room| tiers.has(room.tier)) {
        let rect = room.rect;
        let cells = (rect.y..rect.y + rect.height)
            .flat_map(|y| (rect.x..rect.x + rect.width).map(move |x| (x, y)));
        free.extend(
            cells
                .filter(|&cell| !in_front(cell, room.door) && cell != room.door)
                .filter(|&cell| free_for_bench(level, cell) && !taken.contains(&cell)),
        );
    }
    free.sort_by_key(|&(x, y)| (y, x));
    let fronts = fronts(level);
    let (last, first): (Vec<_>, Vec<_>) =
        free.iter().copied().partition(|cell| fronts.contains(cell));
    let mut chosen: Vec<(i64, i64)> = Vec::new();
    for (cells, spread) in [
        (&first, true),
        (&first, false),
        (&last, true),
        (&last, false),
    ] {
        for &cell in cells {
            if chosen.len() == count {
                return chosen;
            }
            let crowded = chosen.iter().any(|&one| touches(one, cell));
            if !chosen.contains(&cell) && !(spread && crowded) {
                chosen.push(cell);
            }
        }
    }
    chosen
}

/// The cells players stand in to use the furniture on `level` that opens.
fn fronts(level: &Level) -> BTreeSet<(i64, i64)> {
    (level.furniture())
        .filter(|piece| Holder::of(piece.furniture).is_some())
        .flat_map(|piece| piece.cells().map(move |cell| piece.facing.beside(cell)))
        .collect()
}

/// Whether `cell` is just inside `door`: beside it, not diagonally.
fn in_front(cell: (i64, i64), door: (i64, i64)) -> bool {
    (cell.0 - door.0).abs() + (cell.1 - door.1).abs() == 1
}

/// Whether two cells are next to each other, diagonals too.
pub(super) fn touches(a: (i64, i64), b: (i64, i64)) -> bool {
    a != b && (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1
}
