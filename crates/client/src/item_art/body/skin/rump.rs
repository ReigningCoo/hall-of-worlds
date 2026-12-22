//! Where a tail grows out of the rump: its root, thick where it leaves the croup and
//! thinning into the tail drawn on from it (`tail.rs`).

use shared::body::{Layout, Tail};

use super::super::tail::tail_path;
use super::blend::{Blend, Solid};
use super::solid::Section;

/// How far along the tail's first bone its root reaches.
const REACH: f32 = 0.45;

pub(super) fn tail_root(blend: &mut Blend, layout: &Layout) {
    let long = layout.parts.tail as f32;
    if long <= 0.0 || matches!(layout.parts.tail_shape, Tail::Fan | Tail::Sickle) {
        return;
    }
    let [(root, thick), (next, thin), ..] = tail_path(layout, long);
    // A stub of a tail (a bear's) has no more root than tail.
    let (thick, thin) = (thick.min(long * 0.25), thin.min(long * 0.25));
    let rings = &layout.spine.rings;
    let inside = (rings[1].along - rings[0].along) as f32;
    let axes = super::super::trunk::Axes::of(layout);
    let end = root.lerp(next, REACH);
    let slim = thick + (thin - thick) * REACH;
    let sections = [
        Section::new(root + axes.along * inside * 0.6, thick * 2.0, thick * 1.5),
        Section::new(root, thick * 1.3, thick * 1.25),
        Section::new(end, slim * 0.9, slim * 0.9),
    ];
    blend.add(Solid::chain(&sections), thick * 1.6);
}
