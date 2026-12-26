//! Snakes: one smooth body from the tip of the tail to the nose, flat underneath, with a
//! narrow neck and a head of each kind's shape, its pattern laid out along it
//! (`marks.rs`), and in colours of their own its eyes, the line of its mouth and its
//! tongue. It is built straight: it lies in curves by its bones (`model/coils.rs`,
//! `animation`'s slither).

use bevy::prelude::*;
use shared::body::{Layout, RINGS};

use super::details::{on_both, outwards, shade};
use super::ovals::{Oval, through};
use super::reptiles::Head;
use super::reptiles::eye::{self, Eye};
use super::tail::tail_path;
use super::trunk::{Axes, middle_of, ring_at};
use super::{Colours, Shaped, Triangle, coat_colour, limb_of, skin};

mod kinds;
pub(super) mod marks;

use kinds::Kind;

const CORNERS: usize = 16;
/// How many ovals the trunk and the tail have.
const TRUNK: usize = 84;
const TAIL: usize = 12;
/// How flat it is underneath.
const FLAT: f32 = 0.6;

const DARK: [u8; 3] = [24, 19, 16];
const TONGUE: [u8; 3] = [120, 26, 34];

/// Whether a body is drawn as a snake's (a wyrm's is a dragon's, `skin::is_wyrm`).
pub(in crate::item_art) fn is_snake(layout: &Layout) -> bool {
    let parts = &layout.parts;
    parts.slither
        && !parts.fins
        && !skin::is_wyrm(layout)
        && layout.upper.is_none()
        && layout.frame().is_none()
}

/// Its ovals from the tip of the tail to the nose.
fn ovals(layout: &Layout) -> Vec<Oval> {
    let axes = Axes::of(layout);
    let rings = &layout.spine.rings;
    let on_trunk = |along: f32| {
        let ring = ring_at(rings, along);
        let high = (ring.belly + ring.back) as f32 / 2.0;
        let middle = middle_of(&axes, &ring);
        Oval::new(middle, axes.along, Vec3::Y, ring.half as f32, high)
    };
    let mut ovals = Vec::new();
    let (rear, front) = (0.0, rings[RINGS - 1].along as f32);
    let last = on_trunk(rear);
    if layout.parts.tail > 0 {
        let tip = tail_path(layout, layout.parts.tail as f32)[3].0;
        ovals.extend((0..TAIL).map(|at| {
            let share = 1.0 - at as f32 / TAIL as f32;
            let thick = (1.0 - share.powf(1.35)).max(0.04);
            let high = last.up * thick;
            let on = last.at.lerp(tip, share).with_y(high + 1.0);
            Oval::new(on, axes.along, Vec3::Y, last.across * thick, high)
        }));
    }
    let step = (front - rear) / TRUNK as f32;
    ovals.extend((0..=TRUNK).map(|at| on_trunk(rear + step * at as f32)));
    let Some(shape) = kinds::head_shape(layout) else {
        return flat(ovals);
    };
    let kind = Kind::of(layout);
    let head = Head::of(layout, &shape);
    let first = kinds::oval(&kind, &head, 0.0);
    // Narrowest just behind the head.
    let thick = layout.neck.radius as f32 * kind.neck;
    let from = *ovals.last().unwrap_or(&last);
    ovals.extend([0.3, 0.62, 0.86].map(|share| {
        let t = (share * 1.2_f32).min(1.0);
        let size = |body: f32| body + (thick - body) * t * t * (3.0 - 2.0 * t);
        let on = from.at.lerp(first.at, share);
        let on = on.with_y(on.y.max(size(from.up) + 1.0));
        Oval::new(
            on,
            first.at - from.at,
            Vec3::Y,
            size(from.across),
            size(from.up),
        )
    }));
    ovals.extend(kinds::outline(&kind).map(|[along, ..]| kinds::oval(&kind, &head, along)));
    flat(ovals)
}

fn flat(mut ovals: Vec<Oval>) -> Vec<Oval> {
    for oval in &mut ovals {
        oval.flat = FLAT;
    }
    ovals
}

/// The skin, all in the coat's colour.
pub(super) fn build(layout: &Layout) -> Shaped {
    let mut body = through(&ovals(layout), CORNERS, None, [true, true]);
    // Limbs of the body it is changing from or into.
    let mut others = Vec::new();
    for limb in layout.limbs() {
        limb_of(&mut others, layout, limb);
    }
    body.add_hard(others);
    body
}

/// What is in colours of its own on it.
pub(super) fn details(details: &mut Shaped, layout: &Layout, colours: &Colours) {
    let Some(shape) = kinds::head_shape(layout) else {
        return;
    };
    let kind = Kind::of(layout);
    let head = Head::of(layout, &shape);
    let on = |along: f32, turn: f32| {
        let mut from = kinds::oval(&kind, &head, along);
        from.flat = FLAT;
        let at = from.point(turn);
        (at, (at - from.at).normalize_or(Vec3::X))
    };
    let (at, out) = on(kind.eye, 0.08);
    let eye = Eye {
        at,
        out: (out + head.way([0.35, 0.0, 0.0])).normalize_or(out),
        ahead: head.way([1.0, 0.0, 0.0]),
        half: kind.eye_half * head.long,
        iris: kind.iris,
        lids: shade(coat_colour(layout, colours), 0.5),
        slit: true,
    };
    eye::build(details, &eye);
    details.add_smooth(on_both(mouth(&on, head.long)));
    let nostril = on(0.93, 0.1);
    let side = nostril.1.cross(head.way([1.0, 0.0, 0.0]));
    let ahead = head.way([1.0, 0.0, 0.0]);
    let size = head.long * 0.02;
    let point = |a: f32, b: f32| nostril.0 + nostril.1 * size * 0.4 + (ahead * a + side * b) * size;
    let hole = [[point(1.0, 0.0), point(-0.6, 0.8), point(-0.6, -0.8)]];
    details.add_hard(on_both(hole.map(|face| outwards(face, nostril.1)).to_vec()));
    details.paint(DARK);
    details.add_hard(tongue(&head));
    details.paint(TONGUE);
}

/// The left half of its mouth's line.
fn mouth(on: &impl Fn(f32, f32) -> (Vec3, Vec3), long: f32) -> Vec<Triangle> {
    const STEPS: usize = 6;
    let row = |step: usize| {
        let t = step as f32 / STEPS as f32;
        let (at, out) = on(0.28 + 0.71 * t, -0.03 + 0.012 * (t * 6.0).sin());
        let half = Vec3::Y * long * 0.012 * (0.4 + t.min(0.6));
        [
            at + out * long * 0.004 + half,
            at + out * long * 0.004 - half,
        ]
    };
    (0..STEPS)
        .flat_map(|step| {
            let ([a, b], [c, d]) = (row(step), row(step + 1));
            [[a, b, d], [a, d, c]].map(|face| outwards(face, Vec3::X))
        })
        .collect()
}

/// Out of its mouth, forked, seen from above and below.
fn tongue(head: &Head) -> Vec<Triangle> {
    let at = |along: f32, across: f32, up: f32| head.at([along, up, across]);
    let (from, fork) = (at(0.96, 0.0, -0.01), at(1.2, 0.0, -0.015));
    let wide = head.way([0.0, 0.0, 1.0]) * head.long * 0.016;
    let mut top = vec![
        [from - wide, from + wide, fork + wide],
        [from - wide, fork + wide, fork - wide],
    ];
    for side in [1.0, -1.0] {
        top.push([fork + wide, fork - wide, at(1.36, 0.07 * side, 0.02)]);
    }
    let up: Vec<Triangle> = top.iter().map(|face| outwards(*face, Vec3::Y)).collect();
    let down = top.iter().map(|face| outwards(*face, Vec3::NEG_Y));
    up.iter().copied().chain(down).collect()
}

#[cfg(test)]
mod tests;
