//! The line along the top of a dragon from the back of its skull to near the tip of its
//! tail, in even steps, for what stands along it.

use bevy::prelude::*;
use shared::body::{Layout, RINGS};

use super::super::Skin;
use super::super::neck_curve::NeckCurve;
use super::super::reptiles::TailLine;
use super::super::trunk::{Axes, middle_of, ring_at};

/// How far apart its places are, in the trunk's length.
const STEP: f32 = 0.105;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum On {
    Neck,
    Back,
    Tail,
}

/// A place along it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub(super) on: On,
    /// How far along the neck, back or tail it is, from its front.
    pub(super) share: f32,
    /// The middle of the body there.
    middle: Vec3,
    /// The top of it.
    pub(super) top: Vec3,
    /// Straight up out of it, and on towards the head.
    pub(super) up: Vec3,
    pub(super) ahead: Vec3,
    pub(super) step: f32,
}

impl Place {
    /// Where the skin is this far round from the top on the left, in degrees, and the way
    /// out of it.
    pub(super) fn round(&self, skin: &Skin, turn: f32) -> (Vec3, Vec3) {
        let (sin, cos) = turn.to_radians().sin_cos();
        let way = Vec3::X * sin + self.up * cos;
        let on = self.middle + way * skin.leaves(self.middle, way, self.step * 6.0);
        (on, skin.way_out(on, self.step * 0.2))
    }
}

pub(super) fn along(layout: &Layout, skin: &Skin) -> Vec<Place> {
    let long = layout.spine.neck_base as f32;
    let step = long * STEP;
    let mut places = Vec::new();
    let mut add = |on: On, share: f32, middle: Vec3, ahead: Vec3, top: Option<Vec3>| {
        let ahead = ahead.normalize_or(Vec3::Z);
        let up = ahead.cross(Vec3::X).normalize_or(Vec3::Y);
        let top = top.unwrap_or_else(|| middle + up * skin.leaves(middle, up, step * 6.0));
        places.push(Place {
            on,
            share,
            middle,
            top,
            up,
            ahead,
            step,
        });
    };
    let shares = |long: f32| {
        let count = (long / step).round().max(1.0) as usize;
        (0..count).map(move |at| (at as f32 + 0.5) / count as f32)
    };
    let neck = NeckCurve::of(layout);
    for share in shares((neck.chin - neck.root).length()) {
        // Down from the skull.
        let at = 1.0 - share;
        add(On::Neck, share, neck.at(at), neck.along(at), None);
    }
    let (axes, rings) = (Axes::of(layout), &layout.spine.rings);
    let (hips, front) = (rings[1].along as f32, rings[RINGS - 1].along as f32);
    for share in shares(front - hips) {
        let ring = ring_at(rings, front + (hips - front) * share);
        add(On::Back, share, middle_of(&axes, &ring), axes.along, None);
    }
    if let Some(line) = TailLine::of(layout) {
        for share in shares(layout.parts.tail as f32 * 0.94) {
            let oval = line.oval(share * 0.94);
            let top = oval.point(0.25);
            add(On::Tail, share, oval.at, -oval.along, Some(top));
        }
    }
    places
}
