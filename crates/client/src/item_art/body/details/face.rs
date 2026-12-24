//! A face to lay things on: places on the skin of a measured head, from its line out,
//! and what sort of animal's it is.

use bevy::prelude::*;
use shared::body::{Ears, Feet, HEAD_RINGS, HeadShape, Layout, People, Toes, Wings};

use super::super::trunk::ring_at;
use super::{HeadAxes, Skin, Triangle};

/// What a face is like, by what else its animal has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art::body) enum Kind {
    /// A horse's or a donkey's: a long soft muzzle.
    Horse,
    /// A camel's or a llama's.
    Camel,
    /// A cow's, a buffalo's or a bison's: broad, with a wide bare muzzle.
    Cow,
    /// A sheep's or a deer's, with a bare nose.
    Cloven,
    /// Ending in a flat round snout.
    Pig,
    /// A rabbit's or a hare's, with great eyes at its sides.
    Rabbit,
    /// A bear's, with little eyes.
    Bear,
    /// A dog's: eyes to the front, with coloured irises.
    Hunter,
    /// A cat's: broad and short, with a small nose.
    Cat,
    /// A bat's: little dark eyes over a short snout.
    Bat,
    /// A lizard's: a long jaw with the eyes high at its sides.
    Reptile,
    /// A bird's, whose beak is laid on it (`beak.rs`).
    Bird,
}

impl Kind {
    pub(in crate::item_art::body) fn of(layout: &Layout, shape: &HeadShape) -> Self {
        let [_, skull, .., before, nose] = &shape.rings;
        match layout.parts.people {
            People::Kobold | People::Lizardfolk => return Kind::Reptile,
            People::Minotaur => return Kind::Cow,
            People::Birdfolk => return Kind::Bird,
            _ => {}
        }
        if layout.parts.sprawl || layout.parts.slither {
            return Kind::Reptile;
        }
        match (layout.parts.feet, layout.parts.toes) {
            (Feet::Hooves, Toes::One) => Kind::Horse,
            (Feet::Hooves, Toes::Pads) => Kind::Camel,
            (Feet::Hooves, _) if nose.half * 10 > before.half * 9 => Kind::Pig,
            // As broad across the brow as a third of its length.
            (Feet::Hooves, _) if skull.half * 3 > nose.along => Kind::Cow,
            (Feet::Hooves, _) => Kind::Cloven,
            (Feet::Plantigrade, _) => Kind::Bear,
            _ if layout.parts.wings == Wings::Leather => Kind::Bat,
            _ if layout.parts.ear_shape == Ears::Long => Kind::Rabbit,
            // As blunt at the nose as a sixth of its length across.
            _ if nose.half * 6 > nose.along => Kind::Cat,
            _ => Kind::Hunter,
        }
    }
}

pub(in crate::item_art::body) struct Face<'a> {
    axes: HeadAxes,
    shape: &'a HeadShape,
    skin: &'a Skin,
    /// The skin's triangles about the head: they cut off its corners a little.
    drawn: Vec<Triangle>,
    pub(in crate::item_art::body) kind: Kind,
    /// From where the head sits on the neck to its nose.
    pub(in crate::item_art::body) long: f32,
}

/// A place on the skin and which way is out of it there.
#[derive(Clone, Copy)]
pub(in crate::item_art::body) struct Spot {
    pub(in crate::item_art::body) at: Vec3,
    pub(in crate::item_art::body) out: Vec3,
}

impl<'a> Face<'a> {
    pub(in crate::item_art::body) fn of(
        layout: &Layout,
        shape: &'a HeadShape,
        skin: &'a Skin,
        drawn: &[Triangle],
    ) -> Self {
        let axes = HeadAxes::of(layout, shape);
        let long = (shape.rings[HEAD_RINGS - 1].along as f32).max(1.0);
        let middle = axes.at(long / 2.0, 0.0, 0.0);
        let near = |face: &&Triangle| face.iter().any(|at| at.distance(middle) < long);
        Face {
            axes,
            drawn: drawn.iter().filter(near).copied().collect(),
            shape,
            skin,
            kind: Kind::of(layout, shape),
            long,
        }
    }

    /// A point inside the head, this share of the way to the nose, in the middle of it.
    pub(in crate::item_art::body) fn inside(&self, share: f32) -> Vec3 {
        let ring = ring_at(&self.shape.rings, self.long * share);
        let up = (ring.back - ring.belly) as f32 / 2.0;
        self.axes.at(self.long * share, up, 0.0)
    }

    /// The end of the snout: its middle, and half its width and height there.
    pub(in crate::item_art::body) fn snout(&self) -> (Vec3, f32, f32) {
        let nose = &self.shape.rings[HEAD_RINGS - 1];
        let deep = (nose.belly + nose.back) as f32 / 2.0;
        (self.inside(1.0), nose.half as f32, deep)
    }

    /// A direction in the head's own: across, up and forwards.
    pub(in crate::item_art::body) fn way(&self, across: f32, up: f32, forward: f32) -> Vec3 {
        let way = self.axes.at(forward, up, across) - self.axes.at(0.0, 0.0, 0.0);
        way.normalize_or(Vec3::Y)
    }

    /// The skin met this way from a point inside the head.
    pub(in crate::item_art::body) fn on(&self, from: Vec3, way: Vec3) -> Spot {
        let far = self.skin.leaves(from, way, self.long);
        let out = self.skin.way_out(from + way * far, self.long * 0.03);
        // Where it is drawn, by the triangle met nearest to there.
        let far = (self.drawn.iter())
            .filter_map(|face| met(face, from, way))
            .min_by(|a, b| (a - far).abs().total_cmp(&(b - far).abs()))
            .unwrap_or(far);
        Spot {
            at: from + way * far,
            out,
        }
    }

    /// The skin this share of the way to the nose, `turn` degrees up from level round
    /// the left side of the head.
    pub(in crate::item_art::body) fn round(&self, share: f32, turn: f32) -> Spot {
        let (up, across) = turn.to_radians().sin_cos();
        self.on(self.inside(share), self.way(across, up, 0.0))
    }
}

/// How far this way from a point a triangle is met, if it is.
fn met([a, b, c]: &Triangle, from: Vec3, way: Vec3) -> Option<f32> {
    let (ab, ac) = (*b - *a, *c - *a);
    let across = way.cross(ac);
    let size = ab.dot(across);
    if size.abs() < f32::EPSILON {
        return None;
    }
    let to = from - *a;
    let u = to.dot(across) / size;
    let turned = to.cross(ab);
    let v = way.dot(turned) / size;
    let far = ac.dot(turned) / size;
    // A little over its edges, so none is missed between two.
    (u >= -0.001 && v >= -0.001 && u + v <= 1.001 && far > 0.0).then_some(far)
}

impl Spot {
    /// This moved off the skin by `far`.
    pub(in crate::item_art::body) fn off(&self, far: f32) -> Vec3 {
        self.at + self.out * far
    }

    /// Two directions along the skin here: as near this way as can be, and square to it.
    pub(in crate::item_art::body) fn along(&self, way: Vec3) -> (Vec3, Vec3) {
        let along = (way - self.out * way.dot(self.out)).normalize_or(Vec3::Z);
        (along, self.out.cross(along))
    }
}
