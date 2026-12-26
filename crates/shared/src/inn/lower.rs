//! The lower floor (owner's design): the staff's quarters round the room of
//! the circle.
//!
//! From the north (`y` 0): the common room, which the stairs from the kitchen
//! come down into, an archway to the hall, and off the hall two bunk rooms,
//! two stores, a wash room and one for linen. A corridor 2 wide leads on from
//! it and all the way round the circle's round room, whose walls are 3 thick
//! or more. Off that corridor's outer side the staff's own rooms: cooks' and one nobody
//! has down the west, waiters' down the east, Garrick's between the barkeeps'
//! along the south. Every door is closed, none locked.

use super::builder::{Built, span};
use super::spots::{CIRCLE, CIRCLE_ENTRANCE, in_circle};
use super::{RoomKind, StaffRoom};
use crate::site::Rect;

/// The common room's floor and its archway into the hall.
const COMMON: [Rect; 2] = [span(1, 1, 39, 5), span(19, 6, 21, 6)];
/// The hall, the way on from it, and the four sides of the corridor round the
/// circle's room.
const CORRIDOR: [Rect; 6] = [
    span(1, 7, 39, 8),
    span(19, 9, 21, 13),
    span(5, 14, 35, 15),
    span(5, 43, 35, 44),
    span(5, 16, 6, 42),
    span(34, 16, 35, 42),
];
/// The small rooms off the hall's south side, 5 × 3: each one's west column.
const OFF_HALL: [(i64, RoomKind); 6] = [
    (1, RoomKind::Store),
    (7, RoomKind::Bunkroom),
    (13, RoomKind::WashRoom),
    (23, RoomKind::Linen),
    (29, RoomKind::Bunkroom),
    (35, RoomKind::Store),
];
/// The rooms down the west side, from the north, and down the east.
const WEST: [StaffRoom; 4] = [
    StaffRoom::Cook,
    StaffRoom::Cook,
    StaffRoom::Cook,
    StaffRoom::Nobody,
];
const EAST: [StaffRoom; 4] = [StaffRoom::Waiter; 4];
/// Those rooms' first row, their length, and how far each next one is.
const SIDE_FIRST_Y: i64 = 14;
const SIDE_LENGTH: i64 = 7;
const SIDE_PITCH: i64 = SIDE_LENGTH + 1;
/// The rooms along the south: whose, and their first and last columns.
const SOUTH: [(StaffRoom, i64, i64); 3] = [
    (StaffRoom::Barkeep, 1, 12),
    (StaffRoom::Garrick, 14, 26),
    (StaffRoom::Barkeep, 28, 39),
];

/// The lower floor.
pub(super) fn build() -> Built {
    let mut built = Built::new();
    built.room(RoomKind::CommonRoom, COMMON.to_vec());
    built.room(RoomKind::Corridor, CORRIDOR.to_vec());
    built.room(RoomKind::Circle, circle());
    for (x, kind) in OFF_HALL {
        let room = built.room(kind, vec![span(x, 10, x + 4, 12)]);
        built.door((x + 2, 9), Some(room), false);
    }
    for (whose, x, door_x) in [(WEST, 1, 4), (EAST, 37, 36)] {
        for (n, whose) in (0..).zip(whose) {
            let y = SIDE_FIRST_Y + n * SIDE_PITCH;
            let rect = span(x, y, x + 2, y + SIDE_LENGTH - 1);
            let room = built.room(RoomKind::StaffRoom(whose), vec![rect]);
            built.door((door_x, y + SIDE_LENGTH / 2), Some(room), false);
        }
    }
    for (whose, x0, x1) in SOUTH {
        let room = built.room(RoomKind::StaffRoom(whose), vec![span(x0, 46, x1, 48)]);
        built.door(((x0 + x1) / 2, 45), Some(room), false);
    }
    built
}

/// The circle's room, a row of cells at a time, and its way in.
fn circle() -> Vec<Rect> {
    let rows = (CIRCLE.y..CIRCLE.y + CIRCLE.height).filter_map(|y| {
        let mut row = (CIRCLE.x..CIRCLE.x + CIRCLE.width).filter(|&x| in_circle(x, y));
        let first = row.next()?;
        Some(span(first, y, row.next_back().unwrap_or(first), y))
    });
    rows.chain([CIRCLE_ENTRANCE]).collect()
}
