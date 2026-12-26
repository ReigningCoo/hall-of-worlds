//! An animal's skin as one surface: its trunk, neck, head, upper legs and the muscles
//! over them described as simple solids (`solid.rs`, `ringed.rs`, `muscles.rs`),
//! blended where they meet (`blend.rs`) and turned into triangles (`surface.rs`), so
//! no leg or neck is a tube stuck into another. Only four-legged animals' bodies, and
//! a taur's lower one. What is thin (shanks, feet, ears, horns, a tail) is still drawn
//! round its own path, from inside the skin.

use bevy::prelude::*;
use shared::body::{Layout, Role};

use super::Shaped;

mod beast_head;
mod bird;
mod blend;
mod cast;
mod face;
mod grid;
mod hanging;
mod hump;
mod join;
mod muscles;
mod neck;
mod outline;
mod person;
mod reptile;
mod ringed;
mod rump;
mod solid;
mod surface;
mod torso;

pub(super) use beast_head::beast_shape;
pub(super) use bird::{FEATHERED, behind, bird_neck, flies, is_bat, is_bird, skull_rings};
use blend::Blend;
pub(super) use hump::{ONE as ONE_HUMP, TWO as TWO_HUMPS};
pub(super) use join::taur_join;
#[cfg(test)]
pub(super) use person::furthest_out;
pub(in crate::item_art) use person::is_person;
pub(super) use person::{cut_share, has_bones, upper_bone};
pub(in crate::item_art) use reptile::is_wyrm;
pub(super) use reptile::{is_reptile, is_shelled};
pub(super) use ringed::climbs;
#[cfg(test)]
pub(in crate::item_art) use rump::by_the_tail;
pub(super) use rump::{TailRoot, person_tail};

/// Whether a body is drawn as one skin: level on forelegs and hind legs under it, not
/// sprawling out at its sides as a reptile's, with a measured head or none.
pub(super) fn is_animal(layout: &Layout) -> bool {
    layout.spine.pitch >= 45
        && !layout.parts.sprawl
        && (layout.head.shape.is_some() || layout.head.length <= 0)
        && layout.limbs().any(|limb| limb.role == Role::Foreleg)
}

/// Whether a body is one of those this makes: an animal's, a bird's, a bat's or a sprawling
/// reptile's.
fn is_one(layout: &Layout) -> bool {
    is_animal(layout) || flies(layout) || is_reptile(layout)
}

/// The triangles of an animal's skin alone.
#[cfg(test)]
pub(super) fn build(layout: &Layout) -> Shaped {
    Skin::whole(layout).surface().0
}

/// An animal's skin, for drawing it and telling how far a point is outside it.
pub(in crate::item_art) struct Skin(Blend);

impl Skin {
    /// Its trunk alone, with what is part of it: its humps, wool and udder.
    pub(in crate::item_art) fn of_trunk(layout: &Layout) -> Option<Self> {
        is_one(layout).then(|| {
            let mut blend = Blend::default();
            if flies(layout) {
                bird::trunk(&mut blend, layout);
            } else if is_reptile(layout) {
                reptile::trunk(&mut blend, layout);
            } else {
                trunk(&mut blend, layout);
            }
            Skin(blend)
        })
    }

    /// The skin of an animal's trunk, neck, head and upper legs.
    pub(super) fn whole(layout: &Layout) -> Self {
        Skin(solids(layout))
    }

    /// Its triangles, and how big the cubes they are from are: a leg thinner than one
    /// may be missing from them.
    pub(super) fn surface(&self) -> (Shaped, f32) {
        surface::build(&self.0)
    }

    /// Which way is out of it at a point near it, from points `step` about it.
    pub(super) fn way_out(&self, point: Vec3, step: f32) -> Vec3 {
        self.0.way_out(point, step.max(1.0)).1.normalize_or_zero()
    }

    pub(in crate::item_art) fn outside(&self, point: Vec3) -> f32 {
        self.0.outside(point)
    }

    /// `None` for a body not drawn as one skin.
    pub(super) fn of(layout: &Layout) -> Option<Self> {
        is_one(layout).then(|| Skin::whole(layout))
    }
}

/// What it is blended from.
fn solids(layout: &Layout) -> Blend {
    let mut blend = Blend::default();
    if flies(layout) {
        bird::trunk(&mut blend, layout);
        bird::rest(&mut blend, layout);
        return blend;
    }
    if is_reptile(layout) {
        reptile::whole(&mut blend, layout);
        return blend;
    }
    trunk(&mut blend, layout);
    neck::neck_and_head(&mut blend, layout);
    hanging::dewlap(&mut blend, layout);
    muscles::build(&mut blend, layout);
    rump::tail_root(&mut blend, layout);
    blend
}

/// The trunk with what is part of it.
fn trunk(blend: &mut Blend, layout: &Layout) {
    ringed::trunk(blend, layout);
    hump::build(blend, layout);
    hanging::udder(blend, layout);
}

#[cfg(test)]
pub(super) mod tests;
#[cfg(test)]
mod trunk_tests;
