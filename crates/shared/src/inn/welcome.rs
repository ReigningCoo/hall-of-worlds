//! Where a new character starts (inn folk plan PR 4): in their own tier-1
//! room upstairs (`own_rooms`), on the free cell furthest from its door,
//! with Garrick Tailor, the innkeeper, coming in just inside the door to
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
    let keeper = inside_door(OPEN_TIER).expect("a free cell inside the door");
    let start = (free.iter().copied())
        .max_by_key(|&cell| (gap(cell, door), std::cmp::Reverse(cell)))
        .expect("a free cell in the room");
    Welcome {
        start,
        keeper,
        door,
    }
}

/// Where someone comes in to the own room of `tier`: the free cell just inside
/// its door.
pub fn inside_door(tier: u8) -> Option<(i64, i64)> {
    let room = own_rooms().into_iter().find(|room| room.tier == tier)?;
    let up = level(UPSTAIRS)?.level;
    let (rect, (x, y)) = (room.rect, room.door);
    let near = (y - 1..=y + 1).flat_map(|b| (x - 1..=x + 1).map(move |a| (a, b)));
    near.filter(|&(a, b)| rect.contains(a, b) && is_free(&up, a, b))
        .min_by_key(|&(a, b)| ((a - x).abs() + (b - y).abs(), (a, b)))
}

/// A floor cell with no furniture on it.
fn is_free(level: &Level, x: i64, y: i64) -> bool {
    level.cell(x, y) == Cell::Floor && level.furniture_at(x, y).is_none()
}

#[cfg(test)]
mod tests;
