//! A floating body (Bestiary plan PR 16): a floating eye's ball hovering
//! clear of the ground, struck anywhere on it (`Mass`), and its one great eye
//! on its front, struck only from in front and worth more (`Eye`). Both start
//! where it hovers, so a short creature may not reach it at all.

use super::part::{Facing, HitPart, PartKind};
use super::trunk::area;
use crate::body::Layout;

pub(super) fn orb(layout: &Layout, parts: &mut Vec<HitPart>) {
    let spine = &layout.spine;
    let wide = spine.rings.iter().map(|ring| ring.half).max().unwrap_or(0);
    let low = spine.base[1];
    let high = spine.at(spine.neck_base)[1].max(low + 1);
    let middle = (low + high) / 2;
    let eye = (high - low) / 6;
    parts.push(HitPart {
        kind: PartKind::Mass,
        side: None,
        facing: Facing::All,
        low,
        high,
        size: area(high - low, 2 * wide),
    });
    parts.push(HitPart {
        kind: PartKind::Eye,
        side: None,
        facing: Facing::Front,
        low: middle - eye,
        high: middle + eye,
        size: area(2 * eye, 2 * eye),
    });
}
