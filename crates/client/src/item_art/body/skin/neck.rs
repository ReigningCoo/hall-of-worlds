//! The neck in the skin: out of the trunk, along its curve (`neck_curve.rs`) and into a
//! measured head, whose own solid is added here.

use bevy::prelude::*;
use shared::body::{Feet, HEAD_RINGS, HeadShape, Layout, Ring, Toes};

use super::super::head::{HeadAxes, crown, deep_rooted, neck_rings};
use super::super::neck_curve::NeckCurve;
use super::blend::{Blend, Solid};
use super::face;
use super::ringed::Ringed;
use super::solid::{Section, Tube};

/// How far out of the middle of the neck a head's back end may be, in the neck's radius.
const TUCKED: f32 = 0.6;

/// A head's rings with its back end no further out of the neck's crest than the neck
/// is thick, or it would stand out behind the ears as a lump. `along` and `up` are how
/// much of a step each way is out of the crest.
fn behind_neck(rings: &[Ring; HEAD_RINGS], along: f32, up: f32, thick: f32) -> [Ring; HEAD_RINGS] {
    let mut rings = *rings;
    if along > -0.1 {
        return rings;
    }
    let top = (rings[0].back - rings[0].belly) as f32 / 2.0;
    let furthest = ((thick * TUCKED - top * up) / along) as i32;
    if furthest > rings[0].along {
        rings[0].along = furthest.min(rings[2].along - 2);
        let second = (rings[0].along + rings[2].along) / 2;
        rings[1].along = rings[1].along.max(second);
    }
    rings
}

/// A deep neck's three sections as seven, narrowing in a curve: over three, its throat
/// would be bent where the middle one is.
fn eased([base, middle, end]: [Section; 3]) -> [Section; 7] {
    let within = |t: f32| {
        // The curve through all three, the middle one being 0.4 of the way.
        let (b, m, e) = (
            (0.4 - t) * (1.0 - t) / 0.4,
            t * (1.0 - t) / 0.24,
            t * (t - 0.4) / 0.6,
        );
        let mix = |get: fn(&Section) -> f32| get(&base) * b + get(&middle) * m + get(&end) * e;
        Section::new(
            base.at * b + middle.at * m + end.at * e,
            mix(|section| section.half.x),
            mix(|section| section.half.y),
        )
    };
    [
        base,
        within(0.14),
        within(0.27),
        middle,
        within(0.6),
        within(0.8),
        end,
    ]
}

/// The neck, flowing out of the trunk and into the head, and a measured head.
pub(super) fn neck_and_head(blend: &mut Blend, layout: &Layout) {
    let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) else {
        return;
    };
    let rings = neck_rings(layout);
    let curve = NeckCurve::of(layout);
    // Square to the neck, where the first ring is square to the trunk.
    let sections = [0, 1, 2].map(|at| {
        let (middle, across, deep) = rings[at];
        let under = curve.under(at as f32 / 2.0);
        Section::new(middle, across.length(), deep.dot(under).abs())
    });
    let thick = layout.neck.radius as f32;
    let sections = match deep_rooted(layout) || curve.bends() {
        true => eased(sections).to_vec(),
        false => sections.to_vec(),
    };
    let mut neck: Vec<Tube> = (sections.windows(2))
        .map(|pair| Tube::new(pair[0], pair[1]))
        .collect();
    // Blunt, so its end doesn't swallow a small skull and its ears; a bent one is round
    // at its joints, or its throat would gape at them.
    let bent = neck.len() > 2;
    let last = neck.len() - 1;
    // A llama's or a reindeer's would stand out as a corner behind the skull.
    let rounded = deep_rooted(layout) && layout.parts.toes != Toes::One;
    for (at, tube) in neck.iter_mut().enumerate() {
        if !bent || (at == last && !rounded) {
            *tube = tube.blunt();
        }
    }
    blend.add(Solid::Chain(neck), thick * 0.35);
    let axes = HeadAxes::of(layout, &shape);
    let origin = axes.at(0.0, 0.0, 0.0);
    let up = axes.at(0.0, 1.0, 0.0) - origin;
    let along = axes.at(1.0, 0.0, 0.0) - origin;
    let crest = -rings[2].2.normalize_or(Vec3::NEG_Y);
    let behind = behind_neck(&shape.rings, along.dot(crest), up.dot(crest), thick);
    let solid = Ringed::new(origin, along, -up, &behind);
    blend.add_fine(Solid::Ringed(solid), thick * 0.3);
    // A hunter's broad skull stands clear of its neck.
    if deep_rooted(layout) && layout.parts.feet == Feet::Hooves {
        let on_neck = curve.at(0.62) + crest * thick * 0.3;
        nape(blend, &shape, &axes, (on_neck, thick));
    }
    face::build(blend, layout, &shape);
}

/// The crest running on into the back of the skull between the ears, where the neck's
/// end and the head's would leave a dent: from a place on the neck this thick.
fn nape(blend: &mut Blend, shape: &HeadShape, axes: &HeadAxes, (on_neck, thick): (Vec3, f32)) {
    let skull = crown(shape);
    let (along, top, half) = (skull.along as f32, skull.back as f32, skull.half as f32);
    let deep = top * 0.5;
    let tube = Tube::new(
        Section::new(on_neck, thick * 0.62, thick * 0.72),
        Section::new(
            axes.at(along * 0.55, top * 0.76 - deep, 0.0),
            half * 0.72,
            deep,
        ),
    );
    blend.add(Solid::Chain(vec![tube.blunt()]), thick * 0.35);
}
