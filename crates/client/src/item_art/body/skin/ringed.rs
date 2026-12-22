//! Solids through a body's rings (`shared::body::Ring`): the trunk and a measured head,
//! smooth from ring to ring and rounded at the ends, and the neck between them.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Coat, HEAD_RINGS, Layout, RINGS, Ring};

use super::super::head::{HeadAxes, neck_rings};
use super::super::trunk::Axes;
use super::blend::{Blend, Solid};
use super::face;
use super::solid::{Section, Tube, ball};

/// How far past its last ring a solid is rounded, in that ring's smaller half size.
const BLUNT: f32 = 0.4;

/// Where the rump begins to round off towards its tip: this share of the way from the
/// trunk's second ring to its third. From the second itself it would be nearly flat.
const RUMP_FROM: f32 = 0.5;
/// How much wool there is under the belly, and how high its locks stand and how far
/// apart they are, as shares of its thickness and of the trunk's length.
const WOOL_UNDER: f32 = 0.35;
const LOCKS: f32 = 0.15;
const LOCKS_APART: f32 = 0.23;
/// How far out of the middle of the neck a head's back end may be, in the neck's radius.
const TUCKED: f32 = 0.6;

/// How steeply the back still climbs past the rump, 0 on most animals to 1 on a
/// rabbit, whose rump is not rounded off nor its tail high on it.
pub(in crate::item_art::body) fn climbs(layout: &Layout) -> f32 {
    let deep = |ring: Ring| ((ring.belly + ring.back) as f32).max(1.0);
    let [_, from, to, ..] = layout.spine.rings;
    ((deep(to) / deep(from) - 1.0) * 10.0).clamp(0.0, 1.0)
}

/// A solid through rings along a line.
#[derive(Clone, Debug)]
pub(super) struct Ringed {
    base: Vec3,
    along: Vec3,
    /// The way a ring's `belly` is.
    front: Vec3,
    /// Each ring's place along the line, half width, half depth and how far its middle
    /// is towards the front.
    rings: Vec<Vec4>,
    /// How high the locks of a fleece on it stand, and how close they are.
    locks: Vec2,
}

impl Ringed {
    fn new(base: Vec3, along: Vec3, front: Vec3, rings: &[Ring]) -> Self {
        let ring = |ring: &Ring| {
            Vec4::new(
                ring.along as f32,
                (ring.half as f32).max(1.0),
                ((ring.belly + ring.back) as f32 / 2.0).max(1.0),
                (ring.belly - ring.back) as f32 / 2.0,
            )
        };
        Ringed {
            base,
            along,
            front,
            rings: rings.iter().map(ring).collect(),
            locks: Vec2::ZERO,
        }
    }

    /// The ring this far along, curving smoothly through those either side.
    fn ring_at(&self, along: f32) -> Vec4 {
        let last = self.rings.len() - 1;
        let next = (self.rings.iter())
            .position(|ring| ring.x > along)
            .unwrap_or(last)
            .max(1);
        let (a, b) = (self.rings[next - 1], self.rings[next]);
        let before = self.rings[next.saturating_sub(2)];
        let after = self.rings[(next + 1).min(last)];
        let share = ((along - a.x) / (b.x - a.x).max(1.0)).clamp(0.0, 1.0);
        let slope = |p: Vec4, q: Vec4| (q - p) / (q.x - p.x).max(1.0) * (b.x - a.x);
        // Level where the round end begins, so no crease runs round the body there.
        let leaving = match next {
            2 => Vec4::X * (b.x - a.x),
            _ => slope(before, b),
        };
        let ring = curve(a, b, leaving, slope(a, after), share);
        ring.max(Vec4::new(f32::MIN, 1.0, 1.0, f32::MIN))
    }

    pub(super) fn outside(&self, point: Vec3) -> f32 {
        let smooth = self.smooth_outside(point);
        let [high, close] = self.locks.to_array();
        if high == 0.0 || smooth.abs() > high * 8.0 {
            return smooth;
        }
        let from = (point - self.base) * close;
        // Their rows bent, so they don't line up.
        let (y, z) = (from.y + from.z.sin() * 1.1, from.z + from.y.cos() * 0.9);
        smooth - high * from.x.cos() * y.sin() * z.sin()
    }

    fn smooth_outside(&self, point: Vec3) -> f32 {
        let from = point - self.base;
        let up = from.dot(self.along);
        let (x, y) = (from.x, from.dot(self.front));
        let (first, second) = (self.rings[0], self.rings[1]);
        // The first ring is the very tip: a round end from the second out to it.
        if up < second.x {
            let long = (second.x - first.x).max(1.0);
            let share = ((second.x - up) / long).min(1.0);
            let middle = second.w + (first.w - second.w) * share * share;
            let from = Vec3::new(x, y - middle, up - second.x);
            return ball(from, Vec3::new(second.y, second.z, long));
        }
        let ring = self.ring_at(up);
        let past = (up - self.rings[self.rings.len() - 1].x).max(0.0);
        let half = Vec3::new(ring.y, ring.z, ring.y.min(ring.z) * BLUNT);
        ball(Vec3::new(x, y - ring.w, past), half)
    }

    /// The box it is in.
    pub(super) fn bounds(&self) -> [Vec3; 2] {
        (self.rings.iter()).fold([Vec3::MAX, Vec3::MIN], |[low, high], ring| {
            let at = self.base + self.along * ring.x + self.front * ring.w;
            let round = ring.y.max(ring.z);
            let reach = Vec3::new(ring.y, round, round);
            [low.min(at - reach), high.max(at + reach)]
        })
    }
}

/// Between two values, leaving the first and reaching the second at these slopes.
fn curve(a: Vec4, b: Vec4, from: Vec4, to: Vec4, t: f32) -> Vec4 {
    let (t2, t3) = (t * t, t * t * t);
    a * (2.0 * t3 - 3.0 * t2 + 1.0)
        + from * (t3 - 2.0 * t2 + t)
        + b * (3.0 * t2 - 2.0 * t3)
        + to * (t3 - t2)
}

/// The trunk, from the rump to the neck's base.
pub(super) fn trunk(blend: &mut Blend, layout: &Layout) {
    let axes = Axes::of(layout);
    let wool = match layout.parts.coat_shape {
        Coat::Fleece => layout.parts.coat_length,
        _ => 0,
    };
    let mut rings = layout.spine.rings;
    let (from, to) = (rings[1], rings[2]);
    let share = RUMP_FROM * (1.0 - climbs(layout));
    let mix = |a: i32, b: i32| a + ((b - a) as f32 * share).round() as i32;
    rings[1] = Ring {
        along: mix(from.along, to.along),
        half: mix(from.half, to.half),
        belly: mix(from.belly, to.belly),
        back: mix(from.back, to.back),
    };
    let long = (rings[RINGS - 1].along - rings[0].along) as f32;
    rings[0].along -= wool / 2;
    for ring in &mut rings {
        ring.half += wool;
        ring.back += wool;
        ring.belly += (wool as f32 * WOOL_UNDER) as i32;
    }
    let mut solid = Ringed::new(axes.at(0.0), axes.along, axes.front, &rings);
    solid.locks = Vec2::new(wool as f32 * LOCKS, TAU / (long * LOCKS_APART).max(1.0));
    blend.add(Solid::Ringed(solid), 1.0);
}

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

/// The neck, flowing out of the trunk and into the head, and a measured head.
pub(super) fn neck_and_head(blend: &mut Blend, layout: &Layout) {
    let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) else {
        return;
    };
    let rings = neck_rings(layout);
    // Square to the neck, where the first ring is square to the trunk.
    let under = rings[2].2.normalize_or(Vec3::NEG_Y);
    let sections =
        rings.map(|(at, across, deep)| Section::new(at, across.length(), deep.dot(under).abs()));
    let thick = layout.neck.radius as f32;
    // Blunt, so its end doesn't swallow a small skull and its ears.
    let neck = (sections.windows(2)).map(|pair| Tube::new(pair[0], pair[1]).blunt());
    blend.add(Solid::Chain(neck.collect()), thick * 0.35);
    let axes = HeadAxes::of(layout, &shape);
    let origin = axes.at(0.0, 0.0, 0.0);
    let up = axes.at(0.0, 1.0, 0.0) - origin;
    let along = axes.at(1.0, 0.0, 0.0) - origin;
    let crest = -rings[2].2.normalize_or(Vec3::NEG_Y);
    let behind = behind_neck(&shape.rings, along.dot(crest), up.dot(crest), thick);
    let solid = Ringed::new(origin, along, -up, &behind);
    blend.add_fine(Solid::Ringed(solid), thick * 0.3);
    face::build(blend, layout, &shape);
}
