//! Where the inn's staff stand and go (inn folk plan PR 2), worked out from
//! the furniture like `seats`, so they follow the layout: the cooks'
//! stations before the kitchen's hearths and worktables, its stores, the
//! bar staff's places behind the counter and before the racks, where
//! waiters fetch food (just inside the kitchen archway) and drink (the bar's
//! end), and the free cells at each table's corners where they take orders.

use super::seats::seats_and_tables;
use super::spots::{BAR, BREWING_DOOR, KITCHEN_ARCH, STORAGE};
use super::{GROUND, RoomKind, level, rooms};
use crate::door::Side;
use crate::dungeon::Level;
use crate::furniture::{Furniture, Piece};

/// A place to stand, and the cell it faces while there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Post {
    pub at: (i64, i64),
    pub faces: (i64, i64),
}

/// Every place the staff use on the ground floor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffPosts {
    /// Before each of the kitchen's hearths (Ranges, Hearths, Stoves): the
    /// cooks' stations.
    pub stations: Vec<Post>,
    /// Before each of its worktables.
    pub worktables: Vec<Post>,
    /// Before the kitchen's sacks and crates.
    pub stores: Vec<Post>,
    /// Behind the counter facing it, west to east: the bar staff's places.
    pub bar: Vec<Post>,
    /// Before the drink racks along the back wall, west to east.
    pub racks: Vec<Post>,
    /// Just inside the kitchen archway, facing in: where waiters fetch food.
    pub kitchen: Vec<Post>,
    /// Before the counter's ends, past the stools: where waiters fetch
    /// drink.
    pub bar_end: Vec<Post>,
    /// Just inside the brewing room's door, facing on in: where the cleaners
    /// wait with nothing to clear (inn folk plan PR 3).
    pub cleaners: Vec<Post>,
    /// Each table's corners (by `Seat::table`): free cells diagonal to its
    /// corners, facing them. None for a counter's or a fire's.
    pub corners: Vec<Vec<Post>>,
}

/// Where the staff stand, worked out from the ground floor's furniture.
pub fn staff_posts() -> StaffPosts {
    let floor = level(GROUND).expect("the inn has a ground floor").level;
    let kitchen = rooms(GROUND)
        .into_iter()
        .find(|room| room.kind == RoomKind::Kitchen)
        .expect("the inn has a kitchen");
    let in_kitchen = |p: &Piece| p.cells().all(|(x, y)| kitchen.contains(x, y));
    let pieces: Vec<Piece> = floor.furniture().copied().filter(in_kitchen).collect();
    let before = |p: &Piece| beside(&floor, p, |(x, y)| kitchen.contains(x, y));
    let hearths = (pieces.iter())
        .filter(|p| matches!(p.furniture, Furniture::CraftingBench { craft } if craft.is_hearth()));
    let tables = pieces.iter().filter(|p| p.furniture.is_table());
    let stores = (pieces.iter()).filter(|p| {
        matches!(
            p.furniture,
            Furniture::Sacks { .. } | Furniture::Crates { .. }
        )
    });
    let (_, table_pieces) = seats_and_tables();
    StaffPosts {
        stations: hearths.filter_map(&before).collect(),
        worktables: tables.filter_map(&before).collect(),
        stores: stores.filter_map(&before).collect(),
        bar: bar(&floor),
        racks: racks(&floor),
        kitchen: kitchen_inside(&floor),
        bar_end: bar_end(&floor),
        cleaners: brewing_inside(&floor),
        corners: (table_pieces.iter())
            .map(|table| corners(&floor, table))
            .collect(),
    }
}

/// Open floor with no furniture: somewhere to stand.
fn free(floor: &Level, (x, y): (i64, i64)) -> bool {
    floor.is_walkable(x, y) && floor.furniture_at(x, y).is_none()
}

/// A free cell beside the middle of `piece` that `allowed`, its front first
/// (the way it faces), facing it.
fn beside(floor: &Level, piece: &Piece, allowed: impl Fn((i64, i64)) -> bool) -> Option<Post> {
    let cells: Vec<(i64, i64)> = piece.cells().collect();
    let middle = cells[cells.len() / 2];
    let sides = [
        piece.facing,
        Side::South,
        Side::East,
        Side::West,
        Side::North,
    ];
    (sides.into_iter())
        .flat_map(|side| cells_along(&cells, middle).map(move |cell| (side.beside(cell), cell)))
        .find(|&(at, _)| free(floor, at) && allowed(at))
        .map(|(at, faces)| Post { at, faces })
}

/// The piece's cells, its middle first.
fn cells_along(cells: &[(i64, i64)], middle: (i64, i64)) -> impl Iterator<Item = (i64, i64)> + '_ {
    std::iter::once(middle).chain(cells.iter().copied().filter(move |&c| c != middle))
}

/// Behind the counter, facing it (none behind the open ends).
fn bar(floor: &Level) -> Vec<Post> {
    // In the gap behind it.
    let y = BAR.y - 1;
    (BAR.x..BAR.x + BAR.width)
        .filter(|&x| free(floor, (x, y)))
        .map(|x| Post {
            at: (x, y),
            faces: (x, BAR.y),
        })
        .collect()
}

/// Before the racks on the back wall, facing them (not the fireplace).
fn racks(floor: &Level) -> Vec<Post> {
    let y = STORAGE.y;
    (STORAGE.x..STORAGE.x + STORAGE.width)
        .filter(|&x| {
            let rack = (floor.furniture_at(x, y)).is_some_and(|p| {
                matches!(
                    p.furniture,
                    Furniture::BottleRack { .. } | Furniture::CaskRack { .. }
                ) || floor.furniture_on_top_at(x, y).is_some()
            });
            rack && free(floor, (x, y + 1))
        })
        .map(|x| Post {
            at: (x, y + 1),
            faces: (x, y),
        })
        .collect()
}

/// Just inside the kitchen archway, west of it, facing on in.
fn kitchen_inside(floor: &Level) -> Vec<Post> {
    let (x, y) = (KITCHEN_ARCH.x, KITCHEN_ARCH.y);
    [(x - 1, y), (x - 1, y + 1), (x - 1, y - 1), (x - 2, y)]
        .into_iter()
        .filter(|&at| free(floor, at))
        .map(|at| Post {
            at,
            faces: (at.0 - 1, at.1),
        })
        .collect()
}

/// Just inside the brewing room's door, east of it, facing on in.
fn brewing_inside(floor: &Level) -> Vec<Post> {
    let (x, y) = BREWING_DOOR;
    [(x + 1, y), (x + 1, y - 1), (x + 1, y + 1), (x + 2, y)]
        .into_iter()
        .filter(|&at| free(floor, at))
        .map(|at| Post {
            at,
            faces: (at.0 + 1, at.1),
        })
        .collect()
}

/// Before the counter's last two cells at the east end and its first at
/// the west, past the stools, facing it.
fn bar_end(floor: &Level) -> Vec<Post> {
    let y = BAR.y + 1;
    let end = BAR.x + BAR.width - 1;
    [end - 1, end, BAR.x]
        .into_iter()
        .filter(|&x| free(floor, (x, y)))
        .map(|x| Post {
            at: (x, y),
            faces: (x, BAR.y),
        })
        .collect()
}

/// The free cells diagonal to a table's corners, facing them: none for what
/// isn't a table (a counter, a fire).
fn corners(floor: &Level, table: &Piece) -> Vec<Post> {
    let sat_at = matches!(
        table.furniture,
        Furniture::GamesTable { .. } | Furniture::Barrel { .. }
    ) || table.furniture.is_table();
    if !sat_at || matches!(table.furniture, Furniture::BarCounter { .. }) {
        return Vec::new();
    }
    let (x0, y0) = table.at;
    let x1 = x0 + i64::from(table.size.0) - 1;
    let y1 = y0 + i64::from(table.size.1) - 1;
    let room = floor.room(x0, y0);
    [
        (x0, y0, -1, -1),
        (x1, y0, 1, -1),
        (x0, y1, -1, 1),
        (x1, y1, 1, 1),
    ]
    .into_iter()
    .map(|(x, y, dx, dy)| Post {
        at: (x + dx, y + dy),
        faces: (x, y),
    })
    .filter(|post| free(floor, post.at) && floor.room(post.at.0, post.at.1) == room)
    .collect()
}

#[cfg(test)]
mod tests;
