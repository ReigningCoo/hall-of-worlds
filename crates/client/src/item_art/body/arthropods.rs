//! Insects, spiders, scorpions and centipedes, and the lower halves of a drider and a
//! scorpion man: hard plates, each a smooth surface of its own so the edges between them
//! are clear (`plates.rs`), on legs of segments bent at their joints (`legs.rs`), in each
//! kind's own shape (`bodies/`). Eyes, jaws' tips and markings are in colours of their
//! own (`Made::painted`).

use bevy::prelude::*;
use shared::body::{Coat, Layout, Role};

use super::details::shade;
use super::{Colours, Shaped, coat_colour, limb_of};

mod bodies;
mod feelers;
mod grid;
mod jaws;
pub(in crate::item_art) mod legs;
mod plates;
mod tail;

pub(in crate::item_art) use legs::bow;
pub(in crate::item_art) use tail::tail_line;

/// Whether a body, or a taur's lower one, is drawn as one of these.
pub(in crate::item_art) fn is_arthropod(layout: &Layout) -> bool {
    layout.limbs().any(|limb| limb.role == Role::JointedLeg)
}

/// Which of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art) enum Kind {
    Ant,
    Beetle,
    Centipede,
    Scorpion,
    Spider,
}

impl Kind {
    pub(in crate::item_art) fn of(layout: &Layout) -> Self {
        let parts = &layout.parts;
        let legs = (layout.limbs())
            .filter(|limb| limb.role == Role::JointedLeg)
            .count();
        match legs {
            _ if parts.sting || parts.pincers > 0 => Kind::Scorpion,
            _ if parts.coat_shape == Coat::WingCases => Kind::Beetle,
            ..=6 => Kind::Ant,
            7..=8 => Kind::Spider,
            _ => Kind::Centipede,
        }
    }
}

/// A colour beside its shell's.
#[derive(Clone, Copy, Debug)]
enum Paint {
    /// The shell's, this much as light.
    Shade(f32),
    /// The shell's, this share of the way to another.
    Towards([u8; 3], f32),
    Plain([u8; 3]),
}

impl Paint {
    fn on(self, shell: [u8; 3]) -> [u8; 3] {
        match self {
            Paint::Shade(light) => shade(shell, light),
            Paint::Towards(other, share) => std::array::from_fn(|at| {
                let (a, b) = (f32::from(shell[at]), f32::from(other[at]));
                (a + (b - a) * share) as u8
            }),
            Paint::Plain(colour) => colour,
        }
    }
}

/// A body as made: what is in its shell's colour, its trunk apart from all that stands
/// out of it, and what is in others.
#[derive(Default)]
struct Made {
    trunk: Shaped,
    limbs: Shaped,
    painted: Vec<(Shaped, Paint)>,
}

impl Made {
    fn paint(&mut self, piece: Shaped, paint: Paint) {
        self.painted.push((piece, paint));
    }

    /// Triangles shaded smooth, and the same on the right.
    fn paint_both(&mut self, left: Vec<super::Triangle>, paint: Paint) {
        let mut piece = Shaped::default();
        piece.add_smooth(super::details::on_both(left));
        self.paint(piece, paint);
    }
}

/// What a body's shape goes by: where it is and how big, in millimetres.
struct Sizes {
    /// The middle of the back end of its front body, along which the rest is laid.
    base: Vec3,
    /// Its front body's half width and half depth.
    across: f32,
    deep: f32,
    /// Its front body's length, and its abdomen's behind that.
    front: f32,
    rear: f32,
    /// Its head's middle and half sizes, if it has one of its own.
    head: Option<(Vec3, Vec3)>,
}

impl Sizes {
    fn of(layout: &Layout) -> Self {
        let f = |value: i32| value as f32;
        let spine = &layout.spine;
        let head = layout.head;
        let base = super::point(spine.at(0));
        let half = Vec3::new(f(head.half.0), f(head.length) / 2.0, f(head.half.1));
        // Out in front of its body, a little raised.
        let middle = super::point(layout.chin()) + Vec3::new(0.0, half.y * 0.2, half.z * 0.85);
        Sizes {
            base,
            across: f(spine.chest.half.0),
            deep: f(spine.chest.half.1),
            front: f(spine.neck_base),
            rear: f(layout.parts.abdomen),
            head: (head.length > 0).then_some((middle, half)),
        }
    }
}

fn made(layout: &Layout) -> Made {
    let mut made = bodies::build(layout);
    legs::build(&mut made, layout);
    // Limbs of the body it is changing from or into.
    let mut others = Vec::new();
    for limb in layout.limbs().filter(|limb| limb.role != Role::JointedLeg) {
        limb_of(&mut others, layout, limb);
    }
    made.limbs.add_hard(others);
    made
}

/// All of it that is in its shell's colour.
pub(super) fn build(layout: &Layout) -> Shaped {
    let made = made(layout);
    let mut shell = made.trunk;
    shell.add_shaped(made.limbs);
    shell
}

/// Its trunk's faces, for tack to lie on.
pub(super) fn trunk(layout: &Layout) -> Vec<super::Triangle> {
    bodies::build(layout).trunk.triangles
}

/// The plates of a kind whose legs come out so close beside them that nearness can't
/// tell the two apart: a beetle's and a centipede's.
pub(in crate::item_art) fn plates(layout: &Layout) -> Vec<super::Triangle> {
    match Kind::of(layout) {
        Kind::Beetle | Kind::Centipede => trunk(layout),
        _ => Vec::new(),
    }
}

/// Its trunk and everything in colours of its own.
#[cfg(test)]
pub(in crate::item_art) fn body_and_painted(layout: &Layout) -> Vec<super::Triangle> {
    let made = made(layout);
    let painted = (made.painted.into_iter()).flat_map(|(piece, _)| piece.triangles);
    made.trunk.triangles.into_iter().chain(painted).collect()
}

#[cfg(test)]
pub(in crate::item_art) fn trunk_of_shell(layout: &Layout) -> Vec<super::Triangle> {
    trunk(layout)
}

/// What is in colours of its own.
pub(super) fn details(details: &mut Shaped, layout: &Layout, colours: &Colours) {
    let shell = coat_colour(layout, colours);
    for (piece, paint) in made(layout).painted {
        details.add_painted(piece, paint.on(shell));
    }
}

/// A shell's colour as drawn: hard and shining, so the darkest are lighter than the
/// colour named, and its plates show.
pub(in crate::item_art) fn shining(shell: [u8; 3]) -> [u8; 3] {
    const LEAST: u8 = 64;
    shell.map(|value| value + LEAST.saturating_sub(value) / 2)
}

/// How high the top of its back is, if it is one that ends up on it: no taur, nor one
/// that is changing into something else.
pub(in crate::item_art) fn back_height(layout: &Layout) -> Option<f32> {
    let only = layout.limbs().all(|limb| limb.role == Role::JointedLeg);
    if !is_arthropod(layout) || layout.upper.is_some() || !only {
        return None;
    }
    let sizes = Sizes::of(layout);
    Some(sizes.base.y + bodies::back(layout, &sizes))
}

/// How high its belly is, if it drops onto it when it dies: a taur's lower body.
pub(in crate::item_art) fn belly_height(layout: &Layout) -> Option<f32> {
    if !is_arthropod(layout) || layout.upper.is_none() {
        return None;
    }
    let sizes = Sizes::of(layout);
    Some(sizes.base.y - sizes.deep)
}

/// Where its head begins (`z`) and its middle, for a hit's flash: a spider's and a
/// scorpion's too, whose heads are the front of their front bodies.
pub(in crate::item_art) fn head_at(layout: &Layout) -> Option<(f32, f32)> {
    let (middle, half) = Sizes::of(layout).head?;
    Some((middle.z - half.z * 0.8, middle.z))
}

/// How far in front of the trunk's base (`z`) what moves with its head begins, and over
/// how far it passes to it.
pub(in crate::item_art) fn head_from(layout: &Layout) -> Option<(f32, f32)> {
    let sizes = Sizes::of(layout);
    let (middle, half) = sizes.head?;
    Some(match Kind::of(layout) {
        // Its face is part of its front body: only its jaws and feelers move.
        Kind::Spider | Kind::Scorpion => (middle.z + half.z * 0.42, half.z * 0.1),
        _ => (middle.z - half.z * 0.95, half.z * 0.3),
    })
}

#[cfg(test)]
mod tests;
