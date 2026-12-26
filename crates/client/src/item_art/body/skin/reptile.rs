//! A sprawling reptile's skin: its trunk with a tail's thick root growing out of the
//! hips, a neck as stout as its head, its own head (`reptiles/kinds.rs`) with raised
//! eyes and nostrils, and legs out to the sides as far as below the elbow and knee.
//! The rest of the tail and the feet are laid on (`reptiles/`).

use bevy::prelude::*;
use shared::body::{Coat, Layout, Limb, RINGS, Side};

use super::super::head::HeadAxes;
use super::super::neck_curve::NeckCurve;
use super::super::point;
use super::super::reptiles::{self, Head, Kind, TailLine, head_shape, is_leg};
use super::super::trunk::{Axes, middle_of};
use super::blend::{Blend, Solid};
use super::ringed::{self, Ringed};
use super::solid::Section;

/// Whether a body is drawn as a sprawling reptile's: a crocodile's, a lizard's, a
/// tortoise's or a dragon's, one with no legs too (a wyrm's).
pub(in crate::item_art::body) fn is_reptile(layout: &Layout) -> bool {
    (layout.parts.sprawl && layout.limbs().any(is_leg) || is_wyrm(layout))
        && layout.spine.pitch >= 45
        && layout.upper.is_none()
        && (layout.head.shape.is_some() || layout.head.length <= 0)
}

/// Whether it is a dragon lying along the ground with no legs, not a snake.
pub(in crate::item_art) fn is_wyrm(layout: &Layout) -> bool {
    layout.parts.slither && layout.parts.crest > 0
}

/// Whether it is under a shell.
pub(in crate::item_art::body) fn is_shelled(layout: &Layout) -> bool {
    layout.parts.coat_shape == Coat::Shell && layout.parts.coat_length > 0
}

/// The trunk alone, for telling what moves with it: a shell's whole dome.
pub(super) fn trunk(blend: &mut Blend, layout: &Layout) {
    if is_shelled(layout) {
        let (middle, half) = reptiles::shell_room(layout);
        blend.add(Solid::Ball(middle, half), 1.0);
        return;
    }
    ringed::trunk(blend, layout);
}

/// All of it.
pub(super) fn whole(blend: &mut Blend, layout: &Layout) {
    let kind = Kind::of(layout);
    blend.more = kind.more;
    if !is_shelled(layout) {
        ringed::trunk(blend, layout);
    }
    tail(blend, layout);
    neck_and_head(blend, layout, &kind);
    for leg in (layout.limbs()).filter(|leg| leg.side == Side::Left && is_leg(leg)) {
        limb(blend, layout, leg);
    }
}

/// The root of the tail, as wide as the hips where it leaves them.
fn tail(blend: &mut Blend, layout: &Layout) {
    let Some(line) = TailLine::of(layout) else {
        return;
    };
    let axes = Axes::of(layout);
    let inside = middle_of(&axes, &layout.spine.rings[2]);
    let root = line.oval(0.0);
    let mut sections = vec![Section::new(inside, root.across * 1.1, root.up * 1.1)];
    sections.extend([0.0, 0.07, 0.14, 0.21, 0.27].map(|share| {
        let oval = line.oval(share);
        Section::new(oval.at, oval.across, oval.up)
    }));
    blend.add(Solid::chain(&sections), root.across * 0.8);
}

fn neck_and_head(blend: &mut Blend, layout: &Layout, kind: &Kind) {
    let Some(shape) = head_shape(layout) else {
        return;
    };
    let last = layout.spine.rings[RINGS - 1];
    let axes = Axes::of(layout);
    let curve = NeckCurve::of(layout);
    let [thick, high] = kind.neck.map(|share| layout.neck.radius as f32 * share);
    let (across, deep) = (last.half as f32, (last.belly + last.back) as f32 / 2.0);
    let on = curve.along(1.0).normalize_or(Vec3::Z);
    // Wrinkled skin hangs loose where it leaves a shell.
    let sections = [
        Section::new(curve.root - axes.along * deep, across.max(thick), deep),
        Section::new(curve.at(0.3), (across + thick) / 2.0, (deep + high) / 2.0),
        Section::new(curve.at(0.7), thick, high),
        Section::new(curve.chin + on * high * 0.4, thick * 0.9, high * 0.9),
    ];
    blend.add(Solid::chain(&sections), high * 0.8);
    let axes = HeadAxes::of(layout, &shape);
    let origin = axes.at(0.0, 0.0, 0.0);
    let up = axes.at(0.0, 1.0, 0.0) - origin;
    let along = axes.at(1.0, 0.0, 0.0) - origin;
    let solid = Ringed::new(origin, along, -up, &shape.rings);
    blend.add_fine(Solid::Ringed(solid), high * 0.5);
    let head = Head::of(layout, &shape);
    for bump in kind.bumps {
        let half = Vec3::new(bump.half[0], bump.half[1], bump.half[2]) * head.long;
        let at = head.at(bump.at);
        blend.add(Solid::Ball(at, half), half.min_element() * 0.8);
    }
}

/// A leg, out from the side to the elbow or knee and on down below it.
fn limb(blend: &mut Blend, layout: &Layout, leg: &Limb) {
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let (root, bend, ankle) = (joints[0], joints[1], joints[2]);
    let [Some(upper), Some(lower), ..] = leg.bones else {
        return;
    };
    let (top, elbow, low) = (
        upper.radius as f32,
        upper.end_radius as f32,
        lower.end_radius as f32,
    );
    let round = |at: Vec3, thick: f32| Section::new(at, thick, thick);
    let sections = [
        round(root - Vec3::X * root.x * 0.35, top * 1.3),
        round(root.lerp(bend, 0.45), top * 1.12),
        round(bend, elbow * 1.05),
        round(bend.lerp(ankle, 0.35), elbow * 0.98),
        round(bend.lerp(ankle, reptiles::SKIN_TO), low * 0.9),
    ];
    blend.add(Solid::chain(&sections), top * 1.1);
}
