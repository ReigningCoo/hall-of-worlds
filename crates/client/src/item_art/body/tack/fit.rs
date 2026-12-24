//! Where a beast's body is, for tack to lie on: how far out from inside it its surface
//! is any way, by its skin (`skin.rs`) if it is drawn as one, else by its triangles.

use bevy::prelude::*;
use shared::body::{Layout, RINGS, Ring};

use super::super::coat_hair::mane_on;
use super::super::skin::{Skin, is_shelled};
use super::super::trunk::{Axes, middle_of, ring_at};
use super::super::{Triangle, arthropods, neck_and_head, reptiles, trunk_and_coat};

/// How far off a smooth skin tack keeps, as a share of the trunk's length: the skin's
/// flat triangles reach out of its true shape in a hollow (`skin/grid.rs`).
const FLAT: f32 = 0.008;
/// Off a faceted body, whose corners reach out between the places tack is laid by.
const FACETED: f32 = 0.012;

enum Surface {
    Skin(Box<Skin>),
    Faces(Vec<Triangle>),
}

pub(super) struct Fit {
    pub(super) axes: Axes,
    /// The trunk's length.
    pub(super) long: f32,
    /// How far outside the surface tack lies.
    pub(super) clear: f32,
    rings: [Ring; RINGS],
    /// A mane it lies over as well, once asked to (`over_mane`).
    mane: Vec<Triangle>,
    surface: Surface,
}

impl Fit {
    pub(super) fn of(layout: &Layout) -> Self {
        let rings = layout.spine.rings;
        let long = (rings[RINGS - 1].along - rings[0].along) as f32;
        // Over a shell, not the little of the skin that is under it.
        let skin = Skin::of(layout).filter(|_| !is_shelled(layout));
        let (surface, flat) = skin.map_or_else(
            || {
                if is_shelled(layout) {
                    return (Surface::Faces(reptiles::shell_and_neck(layout)), FACETED);
                }
                if arthropods::is_arthropod(layout) {
                    return (Surface::Faces(arthropods::trunk(layout)), FACETED);
                }
                let mut faces = Vec::new();
                trunk_and_coat(&mut faces, layout);
                neck_and_head(&mut faces, layout);
                (Surface::Faces(faces), FACETED)
            },
            |skin| (Surface::Skin(Box::new(skin)), FLAT),
        );
        Fit {
            axes: Axes::of(layout),
            long,
            clear: long * flat,
            rings,
            mane: Vec::new(),
            surface,
        }
    }

    /// The same, lying over an animal's mane too, which would come through what is only
    /// as far out as its skin.
    pub(super) fn over_mane(mut self, layout: &Layout) -> Self {
        if let Surface::Skin(skin) = &self.surface {
            self.mane = mane_on(layout, skin);
        }
        self
    }

    /// The trunk's ring this share of the way from the rump to the neck.
    fn ring(&self, share: f32) -> Ring {
        ring_at(&self.rings, self.rings[0].along as f32 + self.long * share)
    }

    /// The middle of the trunk there.
    pub(super) fn middle(&self, share: f32) -> Vec3 {
        middle_of(&self.axes, &self.ring(share))
    }

    /// The trunk's half width and half depth there.
    pub(super) fn half(&self, share: f32) -> Vec2 {
        let ring = self.ring(share);
        Vec2::new(ring.half as f32, (ring.belly + ring.back) as f32 / 2.0)
    }

    /// How far the surface is from a point inside the body, this way: 0 from outside.
    pub(super) fn reach(&self, from: Vec3, way: Vec3) -> f32 {
        let furthest = |faces: &[Triangle]| {
            (faces.iter())
                .filter_map(|face| crosses(face, from, way))
                .fold(0.0, f32::max)
        };
        match &self.surface {
            Surface::Skin(skin) => {
                (skin.leaves(from, way, self.long * 1.5)).max(furthest(&self.mane))
            }
            Surface::Faces(faces) => furthest(faces),
        }
    }

    /// How far out from the middle the body is at its widest, between these heights and
    /// these places from back to front.
    pub(super) fn beside(&self, [low, high]: [f32; 2], [behind, before]: [f32; 2]) -> f32 {
        let mut most = 0.0_f32;
        for across in 0..5 {
            for up in 0..5 {
                let share = |at: usize| at as f32 / 4.0;
                let from = Vec3::new(
                    0.0,
                    low + (high - low) * share(up),
                    behind + (before - behind) * share(across),
                );
                most = most.max(match &self.surface {
                    // In from outside, as a leg stands apart from the middle.
                    Surface::Skin(skin) => comes_in(skin, from, self.long * 0.6),
                    Surface::Faces(_) => self.reach(from, Vec3::X),
                });
            }
        }
        most + self.clear
    }

    /// Whether a point is where tack may be: outside the body and not touching it.
    pub(super) fn is_clear(&self, at: Vec3) -> bool {
        match &self.surface {
            Surface::Skin(skin) => skin.outside(at) > self.clear,
            // Nothing before it straight ahead.
            Surface::Faces(_) => self.reach(at, Vec3::Z) == 0.0,
        }
    }

    /// A point `out` past where tack lies on the surface, this way from inside.
    pub(super) fn on(&self, from: Vec3, way: Vec3, out: f32) -> Vec3 {
        from + way * (self.reach(from, way) + self.clear + out)
    }
}

/// How far across from a point on the middle a skin is met, coming in from `most`.
fn comes_in(skin: &Skin, from: Vec3, most: f32) -> f32 {
    let step = most / 48.0;
    let inside = |far: f32| skin.outside(from.with_x(far)) < 0.0;
    let mut far = most;
    while far > 0.0 && !inside(far) {
        far -= step;
    }
    let (mut within, mut without) = (far.max(0.0), far + step);
    for _ in 0..5 {
        let middle = (within + without) / 2.0;
        match inside(middle) {
            true => within = middle,
            false => without = middle,
        }
    }
    without
}

/// How far along this way from a point it goes through a triangle.
pub(super) fn crosses([a, b, c]: &Triangle, from: Vec3, way: Vec3) -> Option<f32> {
    let (ab, ac) = (*b - *a, *c - *a);
    let across = way.cross(ac);
    let size = ab.dot(across);
    if size.abs() < 1e-3 {
        return None;
    }
    let to = from - *a;
    let u = to.dot(across) / size;
    let turned = to.cross(ab);
    let v = way.dot(turned) / size;
    let inside = u >= -1e-4 && v >= -1e-4 && u + v <= 1.0002;
    let far = ac.dot(turned) / size;
    (inside && far > 0.0).then_some(far)
}
