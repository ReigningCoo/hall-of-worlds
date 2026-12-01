//! Where a new character starts (inn folk plan PR 4): in their own tier-1
//! room upstairs (`own_rooms`), on the free cell furthest from its door,
//! with Garrick Miller, the innkeeper, coming in just inside the door to
//! welcome them.

use super::{OPEN_TIER, UPSTAIRS, level, own_rooms};
use crate::dungeon::{Cell, Level};

/// The welcome's places upstairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Welcome {
    /// Where the new character stands.
    pub start: (i64, i64),
    /// Where the innkeeper comes in: just inside the room's door.
    pub keeper: (i64, i64),
    /// The room's door.
    pub door: (i64, i64),
}

/// The welcome's places in the tier-1 own room.
pub fn welcome() -> Welcome {
    let room = (own_rooms().into_iter())
        .find(|room| room.tier == OPEN_TIER)
        .expect("the inn has an open own room");
    let up = level(UPSTAIRS).expect("the inn has an upstairs").level;
    let rect = room.rect;
    let free: Vec<(i64, i64)> = (rect.y..rect.y + rect.height)
        .flat_map(|y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
        .filter(|&(x, y)| is_free(&up, x, y))
        .collect();
    let gap = |(x, y): (i64, i64), (a, b): (i64, i64)| (x - a).abs().max((y - b).abs());
    let door = room.door;
    let keeper = (free.iter().copied())
        .filter(|&cell| gap(cell, door) == 1)
        .min_by_key(|&cell| ((cell.0 - door.0).abs() + (cell.1 - door.1).abs(), cell))
        .expect("a free cell inside the door");
    let start = (free.iter().copied())
        .max_by_key(|&cell| (gap(cell, door), std::cmp::Reverse(cell)))
        .expect("a free cell in the room");
    Welcome {
        start,
        keeper,
        door,
    }
}

/// A floor cell with no furniture on it.
fn is_free(level: &Level, x: i64, y: i64) -> bool {
    level.cell(x, y) == Cell::Floor && level.furniture_at(x, y).is_none()
}

#[cfg(test)]
mod tests;
