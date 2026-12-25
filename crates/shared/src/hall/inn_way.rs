//! The Hall's hidden ways into The Way Inn (`shared::inn`): stepping off
//! either edge of the walkway halfway between two gates on that side. Nothing
//! is drawn there and the tile is void like any other: only stepping into it
//! is different (The Way Inn plan, PR 2). With the sides staggered (owner,
//! 2026-12-16), each way in is directly opposite a gate across the walkway.

use super::tile::along_side;
use super::{GATE_SPACING, GatePlace, Side, WALKWAY_ROWS};

/// How far along from a gate (on the same side) the way in is: halfway to the
/// next.
pub const INN_WAY_OFFSET: i64 = GATE_SPACING / 2;

/// Whether `(x, y)` is a way into the inn, and on which side of the walkway:
/// a void tile in a gate's row (just beyond the walkway's edge), halfway
/// between two gates on that side, and so opposite a gate on the other.
pub fn inn_way(x: i64, y: i64) -> Option<Side> {
    let side = match y {
        -1 => Side::North,
        WALKWAY_ROWS => Side::South,
        _ => return None,
    };
    (along_side(x, side) == INN_WAY_OFFSET).then_some(side)
}

/// The walkway tile in front of a way in, where whoever steps through it came
/// from (and goes back to on leaving the inn).
pub fn inn_way_front(x: i64, side: Side) -> (i64, i64) {
    match side {
        Side::North => (x, 0),
        Side::South => (x, WALKWAY_ROWS - 1),
    }
}

/// The way in that the walkway tile `(x, y)` stands in front of, if any: the
/// tile beyond its edge, and on which side. Walking off the walkway from here
/// goes into the inn.
pub fn inn_way_behind(x: i64, y: i64) -> Option<((i64, i64), Side)> {
    let side = match y {
        0 => Side::North,
        y if y == WALKWAY_ROWS - 1 => Side::South,
        _ => return None,
    };
    let way = match side {
        Side::North => (x, -1),
        Side::South => (x, WALKWAY_ROWS),
    };
    inn_way(way.0, way.1).map(|_| (way, side))
}

/// The way in on `side` nearest `x` (west of it when two are as near), as its
/// `x`: where someone standing at `x` goes back to leaving the inn.
pub fn inn_way_near(x: i64, side: Side) -> i64 {
    let past = (along_side(x, side) - INN_WAY_OFFSET).rem_euclid(GATE_SPACING);
    if past <= GATE_SPACING / 2 {
        x - past
    } else {
        x + GATE_SPACING - past
    }
}

/// The way in across the walkway from a gate, as its `x` and side: leaving
/// the inn through it, the gate is straight ahead (the Astrolabe's gate, which
/// everyone steps out opposite).
pub fn inn_way_opposite(gate: GatePlace) -> (i64, Side) {
    (gate.x(), gate.side.other())
}

/// The walkway tile someone leaving the inn for this gate steps out onto:
/// directly opposite it.
pub fn inn_exit(gate: GatePlace) -> (i64, i64) {
    let (x, side) = inn_way_opposite(gate);
    inn_way_front(x, side)
}

/// The gate to leave the inn for that comes out nearest the walkway tile
/// `(x, y)`: in front of a way in, the one opposite it.
pub fn gate_across(x: i64, y: i64) -> GatePlace {
    let side = match y < WALKWAY_ROWS / 2 {
        true => Side::North,
        false => Side::South,
    };
    let across = match side.other() {
        Side::North => -1,
        Side::South => WALKWAY_ROWS,
    };
    GatePlace::at(inn_way_near(x, side), across).expect("a gate is opposite every way in")
}
