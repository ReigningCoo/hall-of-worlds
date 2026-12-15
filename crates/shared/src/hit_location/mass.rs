//! A body of jelly (Bestiary plan PR 14): an ooze or a slime has no head, no
//! limbs and no front, so a blow anywhere lands on its one place, the whole
//! mass, from the ground to its top.

use super::part::{Facing, HitPart, PartKind};
use super::trunk::area;
use crate::body::Layout;

pub(super) fn mass(layout: &Layout, parts: &mut Vec<HitPart>) {
    let spine = &layout.spine;
    let wide = spine.rings.iter().map(|ring| ring.half).max().unwrap_or(0);
    let top = spine.at(spine.neck_base)[1].max(1);
    parts.push(HitPart {
        kind: PartKind::Mass,
        side: None,
        facing: Facing::All,
        low: 0,
        high: top,
        size: area(top, 2 * wide),
    });
}
