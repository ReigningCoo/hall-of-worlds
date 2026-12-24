//! A fish, an eel and a shark: one smooth body from the stalk of the tail to the nose, in
//! each kind's outline (`kinds.rs`), with its markings laid out along it (`marks.rs`),
//! and in colours of their own its fins (`fins.rs`) and its face (`face.rs`). It is built
//! straight: `animation`'s swimming bends it.

use bevy::prelude::*;
use shared::body::Layout;

use super::laid::Laid;
use super::ovals::{Oval, through};
use super::trunk::Axes;
use super::{Colours, HeadAxes, Shaped, limb_of};

mod face;
mod fins;
mod kinds;
pub(super) mod marks;

use kinds::Kind;

/// Whether a body is drawn as a fish's.
pub(in crate::item_art) fn is_fish(layout: &Layout) -> bool {
    let parts = &layout.parts;
    parts.fins && layout.upper.is_none() && layout.frame().is_none()
}

/// Where places are on a fish: along it from the stalk of its tail (0) to its nose (1).
pub(super) struct Line {
    kind: Kind,
    axes: Axes,
    long: f32,
    /// Its half width and half depth at its thickest.
    across: f32,
    deep: f32,
}

impl Line {
    fn of(layout: &Layout) -> Self {
        let axes = Axes::of(layout);
        let nose = match layout.head.shape.filter(|_| layout.head.length > 0) {
            Some(shape) => {
                let last = shape.rings[shape.rings.len() - 1].along as f32;
                HeadAxes::of(layout, &shape).at(last, 0.0, 0.0)
            }
            None => axes.at(layout.spine.neck_base as f32),
        };
        let most = |of: fn(&shared::body::Ring) -> i32| {
            (layout.spine.rings.iter().map(of).max()).map_or(1.0, |most| most.max(1) as f32)
        };
        Line {
            kind: Kind::of(layout),
            long: (nose - axes.at(0.0)).dot(axes.along).max(1.0),
            axes,
            across: most(|ring| ring.half),
            deep: most(|ring| (ring.belly + ring.back) / 2),
        }
    }

    fn up(&self) -> Vec3 {
        -self.axes.front
    }

    fn oval(&self, along: f32) -> Oval {
        let [half, back, belly] = self.kind.outline_at(along);
        Oval::new(
            self.axes.at(along * self.long) + self.up() * (back - belly) / 2.0 * self.deep,
            self.axes.along,
            self.up(),
            half * self.across,
            (back + belly) / 2.0 * self.deep,
        )
    }

    /// The skin by how far along it is and how far round, in turns from its left side
    /// over its back.
    fn skin(&self) -> Laid<impl Fn(Vec2) -> Vec3 + '_> {
        Laid {
            point: |place: Vec2| self.oval(place.x.clamp(0.0, 1.0)).point(place.y),
            inside: self.axes.at(0.0),
            step: Vec2::new(0.004, 0.01),
        }
    }
}

/// The skin, all in the coat's colour.
pub(super) fn build(layout: &Layout) -> Shaped {
    let line = Line::of(layout);
    let count = line.kind.ovals;
    let ovals: Vec<Oval> = (0..=count)
        // Closer together at the nose, where it rounds off.
        .map(|at| 1.0 - (1.0 - at as f32 / count as f32).powf(1.35))
        .map(|along| line.oval(along))
        .collect();
    let mut body = through(&ovals, line.kind.corners, None, [true, true]);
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
    let line = Line::of(layout);
    fins::build(details, &line, colours.skin);
    if layout.head.length > 0 {
        face::build(details, &line, colours.skin);
    }
}

#[cfg(test)]
mod tests;
