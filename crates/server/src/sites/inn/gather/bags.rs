//! Bags on the floor moving into the room had (`gather_own_room`): each
//! keeps a cell of its own, at the same place from its old room's door
//! corner (the corner of the room nearest its door) as it was, or the
//! nearest free floor cell to that.

use shared::dungeon::Level;
use shared::furniture::{Piece, free_for_bench};
use shared::inn::{self, OwnRoom, UPSTAIRS};
use shared::item::Item;
use shared::spot::Spot;

use crate::storage::LevelSave;

/// Takes every bag lying outside `room` off the ground: with the cell each
/// lay on.
pub(super) fn outside(save: &mut LevelSave, room: &OwnRoom) -> Vec<((i64, i64), Vec<Item>)> {
    let away: Vec<Spot> = (save.ground.keys())
        .filter(|spot| {
            let (x, y) = spot.cell();
            !room.rect.contains(x, y)
        })
        .copied()
        .collect();
    (away.into_iter())
        .filter_map(|spot| save.ground.remove(&spot).map(|items| (spot.cell(), items)))
        .filter(|(_, items)| !items.is_empty())
        .collect()
}

/// The corner cell of `room` nearest its door.
pub(super) fn door_corner(room: &OwnRoom) -> (i64, i64) {
    let rect = room.rect;
    let (right, bottom) = (rect.x + rect.width - 1, rect.y + rect.height - 1);
    let x = if (room.door.0 - rect.x).abs() <= (room.door.0 - right).abs() {
        rect.x
    } else {
        right
    };
    let y = if (room.door.1 - rect.y).abs() <= (room.door.1 - bottom).abs() {
        rect.y
    } else {
        bottom
    };
    (x, y)
}

/// Where a bag that lay at `from` goes in `room`: as far from its door
/// corner as it was from its own room's (the corner of whichever own room it
/// lay in; from anywhere else, the corner itself).
pub(super) fn spot_for(room: &OwnRoom, from: (i64, i64)) -> (i64, i64) {
    let to = door_corner(room);
    let Some(old) = (inn::own_rooms().into_iter()).find(|old| old.rect.contains(from.0, from.1))
    else {
        return to;
    };
    let was = door_corner(&old);
    let (dx, dy) = ((from.0 - was.0).abs(), (from.1 - was.1).abs());
    let inward = |corner: i64, start: i64| if corner == start { 1 } else { -1 };
    let rect = room.rect;
    (
        to.0 + dx * inward(to.0, rect.x),
        to.1 + dy * inward(to.1, rect.y),
    )
}

/// The room's floor as bags see it: its furniture, and the cells bags lie on.
pub(super) struct Floor {
    room: OwnRoom,
    level: Option<Level>,
}

impl Floor {
    /// The floor of `room` with `staying` on it (its own pieces and those put
    /// down in it).
    pub(super) fn new(room: &OwnRoom, staying: &[Piece]) -> Self {
        let level = inn::level(UPSTAIRS).map(|level| {
            let mut level = level.level;
            for piece in staying {
                if level.furniture_at(piece.at.0, piece.at.1).is_none() {
                    level.place_furniture(*piece);
                }
            }
            level
        });
        Self { room: *room, level }
    }

    /// Lays `items` as a bag on the free floor cell of the room nearest
    /// `wanted`; onto the nearest bag if no cell is free.
    pub(super) fn put(&mut self, save: &mut LevelSave, wanted: (i64, i64), items: Vec<Item>) {
        let rect = self.room.rect;
        let mut cells: Vec<(i64, i64)> = (rect.y..rect.y + rect.height)
            .flat_map(|y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
            .collect();
        let far = |(x, y): (i64, i64)| (x - wanted.0).pow(2) + (y - wanted.1).pow(2);
        cells.sort_by_key(|&(x, y)| (far((x, y)), y, x));
        let bagged = |cell: (i64, i64)| save.ground.keys().any(|spot| spot.cell() == cell);
        let free = |cell: (i64, i64)| match &self.level {
            Some(level) => free_for_bench(level, cell),
            None => true,
        };
        let cell = (cells.iter().copied())
            .find(|&cell| free(cell) && !bagged(cell))
            .or_else(|| cells.iter().copied().find(|&cell| bagged(cell)))
            .unwrap_or(wanted);
        let spot = (save.ground.keys().copied())
            .find(|spot| spot.cell() == cell)
            .unwrap_or(Spot::middle_of(cell));
        save.ground.entry(spot).or_default().extend(items);
    }
}
