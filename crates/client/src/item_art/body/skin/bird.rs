//! A bird's skin: an egg of a body, round at the breast and tapering to the rump, with a
//! neck growing out of the whole of the breast, the skull on it and feathered thighs.
//! Its beak, shanks and feet are laid on (`birds/`), and so are its wings and tail.

use bevy::prelude::*;
use shared::body::{HEAD_RINGS, HeadShape, Layout, Limb, Ring, Role, Side, Wings};

use super::super::birds::tail_root;
use super::super::head::HeadAxes;
use super::super::point;
use super::super::trunk::{Axes, neck_root};
use super::blend::{Blend, Solid};
use super::ringed::Ringed;
use super::solid::Section;

/// The body from the rump's tip to the breast: how far along in the back's length, then
/// its half width, breast and back in the chest's half sizes. A negative breast is above
/// the spine: the rump's tip is high, where the tail grows.
const BODY: [[f32; 4]; 6] = [
    [-0.46, 0.1, -0.24, 0.42],
    [0.08, 0.88, 0.84, 0.8],
    [0.32, 1.0, 1.02, 0.86],
    [0.6, 0.98, 1.04, 0.8],
    [0.84, 0.76, 0.9, 0.62],
    [1.0, 0.48, 0.58, 0.4],
];

/// How many more cubes it is made of than a four-legged animal's, which has so much more
/// to it: birds come in flocks.
const MORE: f32 = -0.42;

/// Whether a body is drawn as a bird's: on two legs, with folded feathered wings and no
/// arms, its head measured. Not a bat.
pub(in crate::item_art::body) fn is_bird(layout: &Layout) -> bool {
    layout.parts.wings == Wings::Folded
        && layout.upper.is_none()
        && (layout.head.shape.is_some() || layout.head.length <= 0)
        && layout.limbs().count() == 2
        && (layout.limbs()).all(|limb| limb.role == Role::Leg && limb.bones[1].is_some())
}

/// How far behind the hips the body goes, in the back's length: less where it is held
/// nearly upright on short legs, as an owl's, or it would reach the ground.
pub(in crate::item_art::body) fn behind(layout: &Layout) -> f32 {
    let down = (layout.spine.pitch as f32).to_radians().cos() * layout.spine.neck_base as f32;
    let room = layout.spine.base[1] as f32 * 0.62;
    (room / down.max(1.0)).min(-BODY[0][0])
}

/// The body alone.
pub(super) fn trunk(blend: &mut Blend, layout: &Layout) {
    let axes = Axes::of(layout);
    let long = layout.spine.neck_base as f32;
    let (across, deep) = layout.spine.chest.half;
    let behind = behind(layout);
    let hips = layout.spine.base[1] as f32;
    let room = |along: f32| (hips * 0.86 + axes.along.y * along) / -axes.front.y;
    let rings = BODY.map(|[along, half, breast, back]| Ring {
        along: (along.max(-behind) * long) as i32,
        half: (half * across as f32) as i32,
        // A chick on its short legs is not on the ground.
        belly: (breast * deep as f32).min(room(along.max(-behind) * long)) as i32,
        back: (back * deep as f32) as i32,
    });
    let solid = Ringed::new(axes.at(0.0), axes.along, axes.front, &rings);
    blend.add(Solid::Ringed(solid), 1.0);
    blend.more = MORE;
}

/// What grows out of it: the neck, the skull and the thighs.
pub(super) fn rest(blend: &mut Blend, layout: &Layout) {
    if let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) {
        neck(blend, layout);
        skull(blend, layout, &shape);
    }
    rump(blend, layout);
    for leg in layout.limbs().filter(|leg| leg.side == Side::Left) {
        thigh(blend, layout, leg);
    }
}

/// The short feathers over the roots of the tail's, from the rump out along it.
fn rump(blend: &mut Blend, layout: &Layout) {
    let long = layout.parts.tail as f32;
    if long <= 0.0 {
        return;
    }
    let (at, way) = tail_root(layout);
    let (across, deep) = layout.spine.chest.half;
    let (across, deep) = (across as f32, deep as f32);
    let on = (layout.spine.neck_base as f32 * 0.24).min(long * 0.6 + across * 0.3);
    let sections = [
        Section::new(at - way * across * 0.3, across * 0.52, deep * 0.42),
        Section::new(at + way * on * 0.45, across * 0.36, deep * 0.24),
        Section::new(at + way * on, across * 0.2, deep * 0.08),
    ];
    blend.add(Solid::chain(&sections), across * 0.5);
}

/// From within the breast up to the skull in one curve, as wide as the breast at first.
fn neck(blend: &mut Blend, layout: &Layout) {
    let axes = Axes::of(layout);
    let (across, deep) = layout.spine.chest.half;
    let thick = layout.neck.radius as f32;
    let [from, over, to] = [
        axes.at(layout.spine.neck_base as f32 * 0.66),
        neck_root(layout),
        point(layout.chin()),
    ];
    // Into the skull, or it would sit on the neck's end.
    let to = to + (to - over).normalize_or(Vec3::Y) * thick * 0.4;
    let wide = |share: f32, base: f32| {
        let left = (1.0 - share).powf(2.2);
        thick + (base - thick).max(0.0) * left
    };
    let sections: Vec<Section> = [0.0, 0.2, 0.38, 0.55, 0.72, 0.87, 1.0]
        .into_iter()
        .map(|share| {
            let at = from.lerp(over, share).lerp(over.lerp(to, share), share);
            let (across, deep) = (across as f32 * 0.76, deep as f32 * 0.76);
            Section::new(at, wide(share, across), wide(share, deep) * 1.04)
        })
        .collect();
    blend.add(Solid::chain(&sections), thick * 0.8);
}

/// How many of a head's rings are its skull: the beak goes on from them.
pub(in crate::item_art::body) fn skull_rings(shape: &HeadShape) -> usize {
    let widest = shape.rings.iter().map(|ring| ring.half).max().unwrap_or(0);
    (3..HEAD_RINGS)
        .find(|at| shape.rings[*at].half * 2 < widest)
        .unwrap_or(HEAD_RINGS)
}

fn skull(blend: &mut Blend, layout: &Layout, shape: &HeadShape) {
    let axes = HeadAxes::of(layout, shape);
    let origin = axes.at(0.0, 0.0, 0.0);
    let up = axes.at(0.0, 1.0, 0.0) - origin;
    let along = axes.at(1.0, 0.0, 0.0) - origin;
    let rings = &shape.rings[..skull_rings(shape)];
    let solid = Ringed::new(origin, along, -up, rings);
    blend.add_fine(Solid::Ringed(solid), layout.neck.radius as f32 * 0.7);
}

/// A drumstick: broad where it leaves the body, thinning to where the scales begin.
fn thigh(blend: &mut Blend, layout: &Layout, leg: &Limb) {
    let [Some(upper), Some(_), ..] = leg.bones else {
        return;
    };
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let (hip, knee, hock) = (joints[0], joints[1], joints[2]);
    let thick = upper.radius as f32;
    let (across, deep) = layout.spine.chest.half;
    let sections = [
        Section::new(hip, across as f32 * 0.38, deep as f32 * 0.52),
        Section::new(knee, thick * 2.1, thick * 2.7),
        Section::new(knee.lerp(hock, 0.45), thick * 1.35, thick * 1.6),
        Section::new(knee.lerp(hock, FEATHERED), thick * 0.62, thick * 0.7),
    ];
    blend.add(Solid::chain(&sections), thick * 2.0);
}

/// How far down from the knee to the hock a leg is feathered.
pub(in crate::item_art::body) const FEATHERED: f32 = 0.82;
