//! The neck, head and face, and a tail.

use super::part::{Facing, HitPart, PartKind};
use super::trunk::area;
use crate::body::Layout;

/// A neck leaning less than this (degrees) carries its head upright on top, as
/// a person's; more, out in front, as a beast's.
const UPRIGHT_UNDER: i32 = 45;

/// The face's share of a head's size, per mille: the rest is the skull.
const FACE_SHARE: u32 = 400;

pub(super) fn neck_and_head(layout: &Layout, parts: &mut Vec<HitPart>) {
    let neck = &layout.neck;
    let chin = layout.chin();
    if neck.length > 0 {
        let root = layout.spine.neck_root();
        parts.push(HitPart {
            kind: PartKind::Neck,
            side: None,
            facing: Facing::All,
            low: root[1].min(chin[1]) - neck.radius,
            high: root[1].max(chin[1]) + neck.radius,
            size: area(neck.length, 2 * neck.radius),
        });
    }
    let head = &layout.head;
    if head.length <= 0 {
        return;
    }
    let (low, high, size) = match head.shape {
        Some(shape) if neck.pitch >= UPRIGHT_UNDER => {
            // Out in front of the neck, its line leaning down by its pitch.
            let (deep, (_, half_long)) = shape.bounds();
            let long = 2 * half_long;
            let drop = long * shape.pitch.clamp(0, 90) / 90;
            let middle = chin[1] - drop / 2;
            let tall = deep.max(drop);
            (middle - tall / 2, middle + tall / 2, area(long, deep))
        }
        _ => (
            chin[1],
            chin[1] + head.length,
            area(head.length, 2 * head.half.0),
        ),
    };
    let face = size * FACE_SHARE / 1000;
    for (kind, facing, size) in [
        (PartKind::Head, Facing::All, size - face),
        (PartKind::Face, Facing::Front, face),
    ] {
        parts.push(HitPart {
            kind,
            side: None,
            facing,
            low: low.max(0),
            high,
            size: size.max(1),
        });
    }
}

/// A tail hangs from the rump, or curls up over the back with a sting.
pub(super) fn tail(layout: &Layout, parts: &mut Vec<HitPart>) {
    let body = &layout.parts;
    if body.tail <= 0 {
        return;
    }
    let spine = &layout.spine;
    let root = spine.at(spine.rings[0].along.min(0))[1];
    let thick = (body.tail / 10).max(20);
    let (low, high) = if body.sting {
        (root, root + body.tail)
    } else {
        ((root - body.tail * 2 / 3).max(0), root + thick)
    };
    parts.push(HitPart {
        kind: PartKind::Tail,
        side: None,
        facing: Facing::Rear,
        low,
        high,
        size: area(body.tail, 2 * thick),
    });
}
