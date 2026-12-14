//! A snake's trunk (Bestiary plan PR 13): a body lying along the ground
//! (`Parts::slither`) has its forebody (Chest) in front, a flank down each
//! side and its back along the top; it lies on its belly, so that is never
//! struck, and its rear is the tail's (`head.rs`).

use super::part::{Facing, HitPart, PartKind};
use super::trunk::area;
use crate::body::{Layout, Side};

pub(super) fn coils(layout: &Layout, parts: &mut Vec<HitPart>) {
    let spine = &layout.spine;
    let rings = &spine.rings;
    let half = rings.iter().map(|ring| ring.half).max().unwrap_or(0);
    let rear = rings[0].along.min(0);
    let length = (spine.neck_base - rear).max(1);
    let middle = spine.at((rear + spine.neck_base) / 2)[1];
    let above = rings.iter().map(|ring| ring.back).max().unwrap_or(0);
    let (low, high) = (0, (middle + above).max(1));
    let one = |kind, side, facing, low, high, size| HitPart {
        kind,
        side,
        facing,
        low,
        high,
        size,
    };
    // The forebody behind the neck: a fifth of its length.
    parts.push(one(
        PartKind::Chest,
        None,
        Facing::All,
        low,
        high,
        area(high, length / 5),
    ));
    for side in Side::BOTH {
        parts.push(one(
            PartKind::Flank,
            Some(side),
            Facing::All,
            low,
            high,
            area(high, length * 4 / 5),
        ));
    }
    parts.push(one(
        PartKind::Back,
        None,
        Facing::All,
        high / 2,
        high,
        area(length, half),
    ));
}
