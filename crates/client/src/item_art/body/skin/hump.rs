//! Humps growing out of the back (`shared::body::Parts::humps`, `hump`): a camel's one
//! or two, each a dome of fat, or the high shoulders of a yak
//! or a bison (`hump_along`), a ridge climbing from the middle of the back and running
//! down to the back of the head.

use bevy::prelude::*;
use shared::body::{Layout, RINGS};

use super::super::head::neck_rings;
use super::super::trunk::{self, Axes};
use super::blend::{Blend, Solid};
use super::solid::Section;

/// Where along the back each of a camel's humps stands, in shares of the way from the
/// hips to the shoulders, and half how long its base is.
pub(in crate::item_art::body) const ONE: ([f32; 1], f32) = ([0.5], 0.36);
pub(in crate::item_art::body) const TWO: ([f32; 2], f32) = ([0.22, 0.82], 0.19);

/// The back at a place along the spine: its highest point, and the trunk's half width
/// and half depth there.
struct Back {
    top: Vec3,
    half: f32,
    deep: f32,
}

impl Back {
    fn at(layout: &Layout, axes: &Axes, along: f32) -> Self {
        let ring = trunk::ring_at(&layout.spine.rings, along);
        let deep = (ring.belly + ring.back) as f32 / 2.0;
        // The nearest ring's place, carried on past the last one.
        let on = axes.along * (along - ring.along as f32);
        Back {
            top: trunk::middle_of(axes, &ring) + on - axes.front * deep,
            half: ring.half as f32,
            deep,
        }
    }
}

pub(super) fn build(blend: &mut Blend, layout: &Layout) {
    let tall = layout.parts.hump as f32;
    if tall <= 0.0 {
        return;
    }
    match (layout.parts.humps, layout.parts.hump_along) {
        (0, _) => {}
        (1, 0) => domes(blend, layout, tall, &ONE.0, ONE.1),
        (1, along) => shoulders(blend, layout, tall, along as f32 / 1000.0),
        _ => domes(blend, layout, tall, &TWO.0, TWO.1),
    }
}

/// A camel's humps at these shares of the back.
fn domes(blend: &mut Blend, layout: &Layout, tall: f32, places: &[f32], long: f32) {
    let axes = Axes::of(layout);
    let body = layout.spine.shoulders as f32;
    let long = body * long;
    for share in places {
        let back = Back::at(layout, &axes, body * share);
        // A dome, sunk a little into the back.
        let half = Vec3::new(back.half * 0.72, tall * 1.2, long);
        let middle = back.top + axes.front * tall * 0.2;
        blend.add(Solid::Ball(middle, half), tall * 0.5);
    }
}

/// High shoulders, rising `tall` over the back at `share` of the way along it.
fn shoulders(blend: &mut Blend, layout: &Layout, tall: f32, share: f32) {
    let axes = Axes::of(layout);
    let body = layout.spine.shoulders as f32;
    let up = -axes.front;
    // A rounded ridge along the top of the back, standing `rise` out of it.
    let ridge = |share: f32, rise: f32, wide: f32| {
        let back = Back::at(layout, &axes, body * share);
        let deep = back.deep * 0.5 + rise * 0.5;
        Section::new(back.top + up * (rise - deep), back.half * wide, deep)
    };
    let neck = neck_rings(layout)[2];
    let thick = layout.neck.radius as f32;
    let end = layout.spine.rings[RINGS - 1].along as f32 / body;
    let sections = [
        ridge(share - 0.6, -tall * 0.1, 0.35),
        ridge(share - 0.25, tall * 0.62, 0.5),
        ridge(share, tall, 0.52),
        ridge(end, tall * 0.6, 0.6),
        Section::new(neck.0, thick * 0.55, thick * 0.6),
    ];
    let sections = match layout.head.length > 0 {
        true => &sections[..],
        false => &sections[..4],
    };
    blend.add(Solid::chain(sections), tall * 0.7);
}
