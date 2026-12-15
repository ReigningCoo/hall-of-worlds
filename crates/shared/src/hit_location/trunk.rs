//! The trunk's parts: a person's waist, belly, chest and back up its upright
//! spine; a beast's breast, flanks, back, belly and rump along its level one;
//! a snake's along its coils (`coils.rs`); a body of jelly's all one (`mass.rs`);
//! a floating eye's ball and eye (`orb.rs`).

use super::part::{Facing, HitPart, PartKind};
use crate::body::{Girdle, Jelly, Layout, Side, Wings};

/// A spine leaning less than this (degrees) is upright, as a person's; more,
/// level, as a beast's.
const UPRIGHT_UNDER: i32 = 45;

pub(super) fn trunk(layout: &Layout, parts: &mut Vec<HitPart>) {
    if layout.parts.floating {
        super::orb::orb(layout, parts);
    } else if layout.parts.jelly != Jelly::None {
        super::mass::mass(layout, parts);
    } else if layout.parts.slither {
        super::coils::coils(layout, parts);
    } else if layout.spine.pitch < UPRIGHT_UNDER {
        upright(layout, parts);
    } else {
        level(layout, parts);
    }
}

fn upright(layout: &Layout, parts: &mut Vec<HitPart>) {
    let spine = &layout.spine;
    let y = |along: i32| spine.at(along)[1];
    // The crotch: the top of the thighs, or the hips' middle with no legs (a
    // taur's upper body).
    let crotch = layout
        .limbs()
        .filter(|limb| limb.girdle == Girdle::Hips)
        .map(|limb| layout.root(limb)[1] - limb.bones[0].map_or(0, |bone| bone.radius))
        .min()
        .unwrap_or(spine.base[1]);
    let (waist, chest, top) = (
        y(spine.waist.along),
        y(spine.chest.along),
        y(spine.neck_base),
    );
    let across = |half: (i32, i32)| 2 * half.0;
    let mut add = |kind, facing, low: i32, high: i32, width: i32| {
        parts.push(HitPart {
            kind,
            side: None,
            facing,
            low,
            high,
            size: area(high - low, width),
        });
    };
    add(
        PartKind::Waist,
        Facing::All,
        crotch,
        waist,
        across(spine.hips.half),
    );
    add(
        PartKind::Belly,
        Facing::Front,
        waist,
        chest,
        across(spine.waist.half),
    );
    add(
        PartKind::Chest,
        Facing::Front,
        chest,
        top,
        across(spine.chest.half),
    );
    add(
        PartKind::Back,
        Facing::Rear,
        waist,
        top,
        across(spine.chest.half),
    );
}

fn level(layout: &Layout, parts: &mut Vec<HitPart>) {
    let spine = &layout.spine;
    let rings = &spine.rings;
    let most = |of: fn(&crate::body::Ring) -> i32| rings.iter().map(of).max().unwrap_or(0);
    let (below, above, half) = (most(|r| r.belly), most(|r| r.back), most(|r| r.half));
    let rear = rings[0].along.min(0);
    let length = (spine.neck_base - rear).max(1);
    let middle = spine.at((rear + spine.neck_base) / 2)[1];
    let (low, high) = (middle - below.max(0), middle + above.max(0));
    let deep = (high - low).max(1);
    let one = |kind, side, facing, low, high, size| HitPart {
        kind,
        side,
        facing,
        low,
        high,
        size,
    };
    parts.push(one(
        PartKind::Chest,
        None,
        Facing::Front,
        low,
        high,
        area(deep, 2 * half),
    ));
    parts.push(one(
        PartKind::Rump,
        None,
        Facing::Rear,
        low,
        high,
        area(deep, 2 * half),
    ));
    let side_kind = if layout.parts.wings == Wings::Folded {
        PartKind::Wing
    } else {
        PartKind::Flank
    };
    for side in Side::BOTH {
        parts.push(one(
            side_kind,
            Some(side),
            Facing::All,
            low + deep / 3,
            high,
            area(deep * 2 / 3, length),
        ));
    }
    parts.push(one(
        PartKind::Back,
        None,
        Facing::All,
        high - deep / 4,
        high,
        area(length, half),
    ));
    parts.push(one(
        PartKind::Belly,
        None,
        Facing::All,
        low,
        low + deep / 3,
        area(length, 2 * half / 3),
    ));
}

/// How big a part is to hit: its area seen from the side, in square
/// centimetres, never 0.
pub(super) fn area(tall: i32, wide: i32) -> u32 {
    let square_mm = i64::from(tall.max(1)) * i64::from(wide.max(1));
    (square_mm / 100).clamp(1, i64::from(u32::MAX)) as u32
}
