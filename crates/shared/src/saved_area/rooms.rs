//! Rooms as runs of cells: towns have too many rooms for a letter each.

use std::collections::BTreeMap;

use crate::dungeon::{Level, RoomId};

/// Each room's cells as runs east, `(x, y, length)`, row by row.
pub(super) fn rooms_of(level: &Level) -> BTreeMap<u16, Vec<(i64, i64, i64)>> {
    let (min_x, min_y, width, height) = level.bounds();
    let mut rooms: BTreeMap<u16, Vec<(i64, i64, i64)>> = BTreeMap::new();
    for y in min_y..min_y + height {
        let mut x = min_x;
        while x < min_x + width {
            let Some(room) = level.room(x, y) else {
                x += 1;
                continue;
            };
            let start = x;
            while x < min_x + width && level.room(x, y) == Some(room) {
                x += 1;
            }
            rooms.entry(room.0).or_default().push((start, y, x - start));
        }
    }
    rooms
}

/// Puts each run's cells in its room; cells off the level are left out
/// (`SavedArea::check` reports them).
pub(super) fn set_rooms(level: &mut Level, rooms: &BTreeMap<u16, Vec<(i64, i64, i64)>>) {
    let (min_x, min_y, width, height) = level.bounds();
    for (&room, runs) in rooms {
        for &(x, y, length) in runs {
            if !(min_y..min_y + height).contains(&y) {
                continue;
            }
            let end = x.saturating_add(length).min(min_x + width);
            for x in x.max(min_x)..end {
                level.set_room(x, y, Some(RoomId(room)));
            }
        }
    }
}
