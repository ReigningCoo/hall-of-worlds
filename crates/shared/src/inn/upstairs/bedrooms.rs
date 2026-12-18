//! Upstairs' bedrooms, where each is and its tier (owner's layout,
//! 2026-12-17): every tier one size (`size`), along the door's wall ×
//! deep, so each room of a tier is like the others.
//!
//! - The crossbar's two rows between the legs: 4 Simple Rooms each, their
//!   doors on it, a wall 3 wide between the middle two (lined up with the
//!   middle wall between the legs, also 3 wide).
//! - Each outer column, from the far north corner south: a Luxury Suite,
//!   two Fine Rooms, then Comfortable Rooms; doors on the leg.
//! - Each inner column (between a leg and the middle wall): Simple Rooms
//!   north of the crossbar; south of it a Simple Room, then Comfortable
//!   Rooms; doors on the leg.
//!
//! Rooms shallower than their column have solid wall behind them, and rows
//! left over at the end of a run stay solid wall.

use super::super::builder::span;
use super::super::spots::{MIDDLE_X, STAIRS};
use super::super::{CORNER_TIER, DEPTH, OPEN_TIER};
use super::{CROSSBAR_Y, LEG_X};
use crate::site::Rect;

/// A tier's room: its length along its door's wall, and how deep it is.
pub(in super::super) fn size(tier: u8) -> (i64, i64) {
    match tier {
        1 => (3, 3),
        2 => (4, 4),
        3 => (5, 7),
        _ => (9, 7),
    }
}

/// The west half of each crossbar row: its rooms' west columns, west to
/// east; the east half mirrors it.
const ROW_X: [i64; 2] = [LEG_X.1 + 2, LEG_X.1 + 6];
/// Which of the north row's west rooms is the open tier's own room: the
/// nearest the stairs.
const OWN_IN_ROW: usize = 1;
/// The outer column's rooms from the far north corner south.
const OUTER: [u8; 8] = [CORNER_TIER, 3, 3, 2, 2, 2, 2, 2];
/// The inner column's rooms north of the crossbar, from it north.
const INNER_NORTH: [u8; 5] = [1, 1, 1, 1, 1];
/// The inner column's rooms south of the crossbar, from it south.
const INNER_SOUTH: [u8; 3] = [1, 2, 2];

/// One bedroom: its tier, floor and door, and whether it is a player's own
/// room.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bedroom {
    pub(super) tier: u8,
    pub(super) rect: Rect,
    pub(super) door: (i64, i64),
    pub(super) own: bool,
}

fn mirror(x: i64) -> i64 {
    2 * MIDDLE_X - x
}

/// A column of rooms along a leg's wall at `door_x`, on its `outward` side
/// (−1 west, 1 east), from row `from` running `step` (−1 north, 1 south), a
/// wall between each, of `tiers`; each as deep as its tier.
struct Run {
    door_x: i64,
    outward: i64,
    from: i64,
    step: i64,
}

impl Run {
    fn rooms(&self, tiers: &[u8]) -> Vec<Bedroom> {
        let mut at = self.from;
        let mut out = Vec::new();
        for &tier in tiers {
            let (long, deep) = size(tier);
            let (y0, y1) = (
                at.min(at + self.step * (long - 1)),
                at.max(at + self.step * (long - 1)),
            );
            let (near, far) = (
                self.door_x + self.outward,
                self.door_x + self.outward * deep,
            );
            debug_assert!(y0 >= 1 && y1 <= DEPTH - 2);
            out.push(Bedroom {
                tier,
                rect: span(near.min(far), y0, near.max(far), y1),
                door: (self.door_x, y0 + (long - 1) / 2),
                own: false,
            });
            at += self.step * (long + 1);
        }
        out
    }
}

/// Every bedroom upstairs: the crossbar's rows, then each side's columns;
/// then the own rooms marked.
pub(super) fn plan() -> Vec<Bedroom> {
    let north_wall = CROSSBAR_Y.0 - 1;
    let south_wall = CROSSBAR_Y.1 + 1;
    let (long, deep) = size(1);
    let mut out = Vec::new();
    for (wall, y0) in [
        (north_wall, north_wall - deep),
        (south_wall, south_wall + 1),
    ] {
        let east = ROW_X.into_iter().rev().map(|x| mirror(x + long - 1));
        for x in ROW_X.into_iter().chain(east) {
            out.push(Bedroom {
                tier: 1,
                rect: span(x, y0, x + long - 1, y0 + deep - 1),
                door: (x + (long - 1) / 2, wall),
                own: false,
            });
        }
    }
    out[OWN_IN_ROW].own = true;
    for west in [true, false] {
        let run = |door_x: i64, outward: i64, from: i64, step: i64| {
            let (door_x, outward) = match west {
                true => (door_x, outward),
                false => (mirror(door_x), -outward),
            };
            Run {
                door_x,
                outward,
                from,
                step,
            }
        };
        let outer = LEG_X.0 - 1;
        let inner = LEG_X.1 + 1;
        out.extend(run(outer, -1, 1, 1).rooms(&OUTER));
        out.extend(run(inner, 1, north_wall - deep - 2, -1).rooms(&INNER_NORTH));
        out.extend(run(inner, 1, south_wall + deep + 2, 1).rooms(&INNER_SOUTH));
    }
    for tier in OPEN_TIER + 1..=CORNER_TIER {
        let nearest = (out.iter_mut())
            .filter(|room| room.tier == tier && room.door.0 < MIDDLE_X)
            .min_by_key(|room| (room.door.0 - STAIRS.0).abs() + (room.door.1 - STAIRS.1).abs());
        nearest.expect("a room of every tier on the west").own = true;
    }
    out
}
