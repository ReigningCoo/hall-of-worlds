//! Where a gate's guards stand round it.

use crate::facing::{Heading, TURN};

/// The ways out from a gate that posts lie on.
pub(super) const WAYS: usize = 16;

/// A ring of cells about 5 from the middle, one for each way from east round
/// by south.
const RING: [(i64, i64); WAYS] = [
    (5, 0),
    (5, 2),
    (4, 4),
    (2, 5),
    (0, 5),
    (-2, 5),
    (-4, 4),
    (-5, 2),
    (-5, 0),
    (-5, -2),
    (-4, -4),
    (-2, -5),
    (0, -5),
    (2, -5),
    (4, -4),
    (5, -2),
];

/// How far round from the way they watch each stands, the boss first, and
/// whether it is further out. None is behind, so the back is always open.
const STANDS: [(i64, bool); 11] = [
    (0, false),
    (2, false),
    (-2, false),
    (3, true),
    (-3, true),
    (1, true),
    (-1, true),
    (4, false),
    (-4, false),
    (5, true),
    (-5, true),
];

/// No post is further from the gate's cell than this, in cells.
pub const FURTHEST_POST: i64 = 8;

/// Where guard `slot` stands from the gate's cell, watching `watch`, and the
/// way it faces: straight out.
pub(super) fn post(watch: usize, slot: u32) -> ((i64, i64), Heading) {
    let (round, further) = STANDS[slot as usize % STANDS.len()];
    let way = (watch as i64 + round).rem_euclid(WAYS as i64) as usize;
    let (x, y) = RING[way];
    let out = |along: i64| match further {
        true => along + (along * 3).div_euclid(5),
        false => along,
    };
    let heading = Heading((way as u32 * (TURN / WAYS as u32)) as u16);
    ((out(x), out(y)), heading)
}
