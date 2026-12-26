//! Wings beside four legs, folded along the back (`body::Wings::Beside`): a place each
//! over and beside the flank it leaves in reach. A bird's in place of forelegs cover
//! their flanks, and are the trunk's (`trunk.rs`); a wyvern walks on its own, which are
//! its forelegs' places (`limbs.rs`).

use super::part::{Facing, HitPart, PartKind};
use super::trunk::area;
use crate::body::{Layout, Side};

/// How long a wing is folded, how tall, and how far it rises over the back, in
/// hundredths of its reach open.
const LONG: i32 = 55;
const TALL: i32 = 20;
const OVER: i32 = 8;

/// How big one of its wings is folded, to hit.
pub(super) fn folded(layout: &Layout) -> u32 {
    let share = |hundredths: i32| layout.parts.wing * hundredths / 100;
    area(share(TALL), share(LONG))
}

pub(super) fn wings(layout: &Layout, parts: &mut Vec<HitPart>) {
    let share = |hundredths: i32| layout.parts.wing * hundredths / 100;
    let rings = &layout.spine.rings;
    let back = rings.iter().map(|ring| ring.back).max().unwrap_or(0);
    let high = layout.spine.at(layout.spine.shoulders)[1] + back + share(OVER);
    for _ in 0..layout.parts.wings.beside() {
        for side in Side::BOTH {
            parts.push(HitPart {
                kind: PartKind::Wing,
                side: Some(side),
                facing: Facing::All,
                low: high - share(TALL),
                high,
                size: folded(layout),
            });
        }
    }
}
