//! Upstairs' two spare rooms (owner, 2026-12-18): the solid block between
//! the inner columns of rooms, north of the crossbar and south of it, made
//! into one large room each for later use. Each is reached from the
//! crossbar by a locked door beside the stairs and a corridor 1 wide
//! through the middle of the 3-wide wall between the crossbar's centre
//! rooms; the corridor is part of the room. Locked, empty, for now.

use super::super::builder::span;
use super::super::spots::{MIDDLE_X, STAIRS};
use super::CROSSBAR_Y;
use crate::site::Rect;

/// One spare room: its floor (the room, then its corridor) and its door.
pub(super) struct Spare {
    pub(super) rects: Vec<Rect>,
    pub(super) door: (i64, i64),
}

/// The larger north room and the smaller south one.
pub(super) fn plan() -> [Spare; 2] {
    let x = MIDDLE_X;
    debug_assert_eq!(STAIRS.0, x);
    let north_wall = CROSSBAR_Y.0 - 1;
    let south_wall = CROSSBAR_Y.1 + 1;
    [
        Spare {
            rects: vec![span(x - 4, 1, x + 4, 22), span(x, 23, x, north_wall - 1)],
            door: (x, north_wall),
        },
        Spare {
            rects: vec![span(x - 3, 35, x + 3, 48), span(x, south_wall + 1, x, 34)],
            door: (x, south_wall),
        },
    ]
}

#[cfg(test)]
mod tests;
