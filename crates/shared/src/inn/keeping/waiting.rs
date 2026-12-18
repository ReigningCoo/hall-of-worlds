//! Where companions waiting at The Way Inn stand (companions' home plan
//! PR 1): with their owner in the Hall or the inn, everyone with them waits
//! in their own rooms, needing no bed. Any free floor cell of a room the
//! character has will do, so this holds however the rooms are laid out.

use super::super::RoomTiers;
use super::super::own_room::own_rooms;
use crate::dungeon::Level;
use crate::furniture::free_for_bench;

/// Up to `count` cells for waiting companions in the own rooms a character
/// has (`tiers`), none in `taken` and none just inside a room's door (so
/// the way in stays clear), spread out: cells not beside another one chosen
/// first, then the rest, each pass north to south then west to east.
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
    let mut chosen: Vec<(i64, i64)> = Vec::new();
    for spread in [true, false] {
        for &cell in &free {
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

/// Whether `cell` is just inside `door`: beside it, not diagonally.
fn in_front(cell: (i64, i64), door: (i64, i64)) -> bool {
    (cell.0 - door.0).abs() + (cell.1 - door.1).abs() == 1
}

/// Whether two cells are next to each other, diagonals too.
pub(super) fn touches(a: (i64, i64), b: (i64, i64)) -> bool {
    a != b && (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1
}
