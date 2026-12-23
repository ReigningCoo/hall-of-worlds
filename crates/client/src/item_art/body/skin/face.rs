//! What a head's rings leave out of a face: brows over the eyes, cheeks or the flat jaw
//! of a grazer, and the soft end of the muzzle, a dog's or a cat's in two whisker pads.

use bevy::prelude::*;
use shared::body::{Coat, HEAD_RINGS, HeadShape, Layout, Toes};

use super::super::details::Kind;
use super::super::head::{HeadAxes, crown};
use super::super::trunk::ring_at;
use super::blend::{Blend, Solid};

/// An oval ball in a head: how far along it is, as a share of the way to the nose; how
/// far across and up from the ring's middle there, and its half width and half height,
/// in the ring's half sizes; and half its length, as a share of the head's.
type Swell = (f32, [f32; 2], [f32; 2], f32);

/// Brow, cheek and muzzle.
fn swells(kind: Kind) -> [Swell; 3] {
    match kind {
        Kind::Horse => [
            (0.24, [0.62, 0.5], [0.4, 0.3], 0.09),
            (0.3, [0.45, -0.35], [0.6, 0.62], 0.19),
            (0.93, [0.0, -0.05], [1.12, 1.05], 0.1),
        ],
        Kind::Camel => [
            (0.27, [0.6, 0.55], [0.42, 0.34], 0.09),
            (0.32, [0.4, -0.3], [0.62, 0.6], 0.16),
            (0.92, [0.0, 0.05], [1.2, 1.05], 0.09),
        ],
        Kind::Cow => [
            (0.31, [0.62, 0.56], [0.36, 0.25], 0.08),
            (0.34, [0.45, -0.35], [0.58, 0.55], 0.16),
            (0.88, [0.0, 0.0], [2.1, 1.45], 0.14),
        ],
        Kind::Cloven => [
            (0.31, [0.62, 0.56], [0.36, 0.25], 0.08),
            (0.34, [0.45, -0.35], [0.58, 0.55], 0.16),
            (0.92, [0.0, 0.0], [1.25, 1.08], 0.09),
        ],
        Kind::Pig => [
            (0.38, [0.55, 0.62], [0.38, 0.3], 0.07),
            (0.3, [0.6, -0.35], [0.6, 0.6], 0.16),
            (0.96, [0.0, 0.05], [1.15, 1.12], 0.045),
        ],
        Kind::Rabbit => [
            (0.38, [0.6, 0.45], [0.42, 0.35], 0.1),
            (0.62, [0.5, -0.25], [0.58, 0.6], 0.16),
            (0.88, [0.3, -0.05], [1.0, 1.0], 0.1),
        ],
        Kind::Cat => [
            (0.43, [0.5, 0.6], [0.4, 0.34], 0.08),
            (0.34, [0.6, -0.3], [0.56, 0.62], 0.16),
            (0.88, [0.42, -0.12], [0.68, 0.74], 0.13),
        ],
        Kind::Bat => [
            (0.4, [0.5, 0.55], [0.44, 0.36], 0.1),
            (0.36, [0.55, -0.2], [0.62, 0.66], 0.2),
            (0.8, [0.36, -0.05], [0.85, 0.9], 0.15),
        ],
        // Ridges over the eyes, the hinge of the jaw and the round of the nose.
        Kind::Reptile => [
            (0.36, [0.6, 0.72], [0.4, 0.34], 0.12),
            (0.2, [0.55, -0.42], [0.56, 0.5], 0.16),
            (0.93, [0.0, 0.12], [1.15, 1.1], 0.07),
        ],
        Kind::Bird => [
            (0.35, [0.0, -0.2], [0.85, 0.8], 0.2),
            (0.2, [0.5, -0.4], [0.5, 0.5], 0.3),
            (0.8, [0.0, 0.0], [0.9, 0.9], 0.12),
        ],
        Kind::Bear | Kind::Hunter => [
            (0.43, [0.5, 0.62], [0.42, 0.36], 0.08),
            (0.34, [0.62, -0.25], [0.55, 0.62], 0.15),
            (0.84, [0.42, -0.05], [0.72, 0.72], 0.12),
        ],
    }
}

pub(super) fn build(blend: &mut Blend, layout: &Layout, shape: &HeadShape) {
    let axes = HeadAxes::of(layout, shape);
    let long = (shape.rings[HEAD_RINGS - 1].along as f32).max(1.0);
    for (share, [across, up], [wide, tall], half_long) in swells(Kind::of(layout, shape)) {
        let ring = ring_at(&shape.rings, long * share);
        let half = ring.half as f32;
        let deep = (ring.belly + ring.back) as f32 / 2.0;
        let middle = (ring.back - ring.belly) as f32 / 2.0;
        let at = axes.at(long * share, middle + up * deep, across * half);
        // Lying along the head, whose line runs down as well as forwards.
        let end = axes.at(long * share + 1.0, middle + up * deep, across * half) - at;
        let (side, thick, on) = (wide * half, tall * deep, half_long * long);
        let half = Vec3::new(
            side,
            (thick * end.z).hypot(on * end.y),
            (on * end.z).hypot(thick * end.y),
        );
        blend.add(Solid::Ball(at, half), long * 0.05);
    }
    topknot(blend, layout, shape, &axes);
}

/// The wool on the crown of a llama or an alpaca, thicker the longer its fleece is.
fn topknot(blend: &mut Blend, layout: &Layout, shape: &HeadShape, axes: &HeadAxes) {
    let parts = &layout.parts;
    if parts.coat_shape != Coat::Fleece || parts.toes != Toes::Pads {
        return;
    }
    let (skull, wool) = (crown(shape), parts.coat_length as f32);
    let half = skull.half as f32;
    let at = axes.at(skull.along as f32 * 0.6, skull.back as f32 * 0.7, 0.0);
    let half = Vec3::new(half * 0.8, half * 0.5, half * 0.85) + Vec3::splat(wool * 0.55);
    blend.add(Solid::Ball(at, half), wool * 0.5);
}
