//! What hangs from an animal's skin: a dewlap, a fold under the neck deepest a little
//! below its middle, and the bag of an udder under the belly in front of the hind legs
//! (its teats, too thin for the skin, are `extras::teats`).

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::Layout;

use super::super::extras;
use super::super::head::neck_rings;
use super::blend::{Blend, Solid};
use super::solid::Section;

/// The dewlap, if the neck has one.
pub(super) fn dewlap(blend: &mut Blend, layout: &Layout) {
    let hang = layout.parts.dewlap as f32;
    if hang <= 0.0 || layout.head.length <= 0 {
        return;
    }
    let rings = neck_rings(layout);
    let thick = layout.neck.radius as f32;
    // The neck's middle and underside a share of the way from the trunk to the head.
    let on = |t: f32| {
        let (from, to, t) = match t < 0.5 {
            true => (rings[0], rings[1], t * 2.0),
            false => (rings[1], rings[2], t * 2.0 - 1.0),
        };
        (from.0.lerp(to.0, t), from.2.lerp(to.2, t))
    };
    let sections = [0.08, 0.3, 0.5, 0.7, 0.88].map(|t| {
        let (middle, under) = on(t);
        let deep = hang * (t * PI).sin().powf(0.7);
        // From inside the neck down to the fold's edge.
        let half = (under.length() * 0.5 + deep) / 2.0;
        let edge = middle + under + under.normalize_or(Vec3::NEG_Y) * deep;
        let at = edge - under.normalize_or(Vec3::NEG_Y) * half;
        Section::new(at, thick * 0.26, half)
    });
    blend.add(Solid::chain(&sections), thick * 0.35);
}

/// The udder's bag, if it has one.
pub(super) fn udder(blend: &mut Blend, layout: &Layout) {
    let size = layout.parts.udder as f32;
    if size <= 0.0 {
        return;
    }
    let middle = extras::udder_at(layout, size);
    let section = |along: f32, up: f32, share: f32| {
        let at = middle + Vec3::new(0.0, up * size, along * size);
        Section::new(at, size * 0.52 * share, size * 0.46 * share)
    };
    // Full behind, running forwards up into the belly.
    let sections = [section(-0.15, 0.0, 1.0), section(0.5, 0.22, 0.7)];
    blend.add(Solid::chain(&sections), size * 0.35);
}
