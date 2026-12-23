//! An animal's leg below its skin (`skin.rs`): from inside the gaskin or forearm, along
//! the skin until it leaves it above the hock or knee, down the cannon to the fetlock and
//! on into its foot. A loft of ovals (`shank/sections.rs`, `ring.rs`) with a hoof, cloven
//! or single (`hoof.rs`), or a paw or pad (`paw.rs`) at its end.

use bevy::prelude::*;
use shared::body::{Ears, Feet, Layout, Limb, Role, Side, Toes};

use super::{Shaped, Skin, Triangle, limb, point};

mod hoof;
mod paw;
mod ring;
mod sections;

/// How far down the bone above the hock or knee the skin's muscles have thinned to the
/// tendons there.
pub(super) const SHANK_FROM: f32 = 0.72;

/// Whether a limb is an animal's leg: its upper part in the skin, the rest a shank.
pub(super) fn has_shank(leg: &Limb) -> bool {
    matches!(leg.role, Role::Foreleg | Role::Hindleg) && leg.bones.iter().flatten().count() >= 3
}

/// Where a leg bends and how thick it is, for drawing it below the skin.
struct Shank {
    /// The hip or shoulder.
    top: Vec3,
    /// The stifle or elbow, the hock or knee, the fetlock and the ground below it.
    joints: [Vec3; 4],
    /// How thick it is at the first three.
    thick: [f32; 3],
    hind: bool,
    /// How long its foot is.
    foot: f32,
}

impl Shank {
    fn of(layout: &Layout, leg: &Limb) -> Self {
        let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
        let bones: Vec<_> = leg.bones.iter().flatten().collect();
        let last = bones.len() - 1;
        Shank {
            top: joints[0],
            joints: [1, 2, last, last + 1].map(|joint| joints[joint]),
            thick: [0, 1, last - 1].map(|bone| bones[bone].end_radius as f32),
            hind: leg.role == Role::Hindleg,
            foot: leg.foot as f32,
        }
    }

    /// Whether the skin's cubes, this big, may miss the leg above it.
    fn is_slender(&self, cube: f32) -> bool {
        self.thick[0] < cube * 0.8
    }
}

/// Every shank and foot of a body: the left ones, and the same mirrored. The skin's
/// triangles are from cubes this big.
pub(super) fn build(body: &mut Shaped, layout: &Layout, skin: &Skin, cube: f32) {
    for leg in (layout.limbs()).filter(|leg| leg.side == Side::Left && has_shank(leg)) {
        let shank = Shank::of(layout, leg);
        let mut foot = Vec::new();
        let end = foot_of(&mut foot, layout, &shank);
        if has_hooves(layout) && shank.foot > 0.0 {
            foot.clear();
        }
        let mut one = Shaped::default();
        let mut rings = sections::of(&shank, end);
        if shank.is_slender(cube) {
            rings.splice(..0, sections::core(&shank));
        }
        ring::loft(&mut one, &rings, skin);
        one.add_smooth(foot);
        body.add_both(one);
    }
}

/// Whether its feet are hooves, drawn apart in their own colour (`details.rs`).
fn has_hooves(layout: &Layout) -> bool {
    layout.parts.feet == Feet::Hooves && layout.parts.toes != Toes::Pads
}

/// Its left hooves, if it has any.
pub(super) fn hooves(layout: &Layout) -> Vec<Triangle> {
    let mut hooves = Vec::new();
    if has_hooves(layout) {
        for leg in (layout.limbs()).filter(|leg| leg.side == Side::Left && has_shank(leg)) {
            let shank = Shank::of(layout, leg);
            if shank.foot > 0.0 {
                foot_of(&mut hooves, layout, &shank);
            }
        }
    }
    hooves
}

/// The foot; where the leg ends in it, if it stands on one.
fn foot_of(foot: &mut Vec<Triangle>, layout: &Layout, shank: &Shank) -> Option<Vec3> {
    if shank.foot <= 0.0 {
        // Tapering to a point.
        let ankle = (shank.joints[2], shank.thick[2] * 0.9);
        limb(foot, &[ankle, (shank.joints[3], shank.thick[2] * 0.3)]);
        return None;
    }
    Some(match (layout.parts.feet, layout.parts.toes) {
        (Feet::Hooves, Toes::One) => hoof::single(foot, shank),
        (Feet::Hooves, Toes::Two) => hoof::cloven(foot, shank, 0.85),
        (Feet::Hooves, Toes::Pads) => paw::pads(foot, shank),
        (feet, _) => paw::toes(foot, shank, feet, layout.parts.ear_shape == Ears::Long),
    })
}

/// A people's cloven hoof below an ankle this thick; where the pastern ends in it.
pub(super) fn person_hoof(foot: &mut Vec<Triangle>, ankle: Vec3, thick: f32) -> Vec3 {
    let ground = ankle.with_y(0.0);
    let shank = Shank {
        top: ankle,
        joints: [ankle, ankle, ankle, ground],
        thick: [thick; 3],
        hind: true,
        foot: thick * 3.4,
    };
    // Further in than an animal's: a people's leg has no fetlock standing out behind.
    hoof::cloven(foot, &shank, 0.45)
}

/// The corners a leg begins with, for tests that they are inside the skin.
#[cfg(test)]
pub(super) fn first_ring(layout: &Layout, leg: &Limb, skin: &Skin) -> Vec<Vec3> {
    let mut one = Shaped::default();
    let rings = sections::of(&Shank::of(layout, leg), None);
    ring::loft(&mut one, &rings[..2], skin);
    one.corners().copied().step_by(6).collect()
}

/// Whether a point of the skin is inside a shank, for tests.
#[cfg(test)]
pub(super) fn hides(layout: &Layout) -> impl Fn(Vec3) -> bool {
    let legs = layout.limbs().filter(|leg| has_shank(leg));
    let shanks: Vec<_> = legs.map(|leg| Shank::of(layout, leg)).collect();
    move |point| {
        shanks.iter().any(|shank| {
            let [upper, joint, ..] = shank.joints;
            let bone = joint - upper;
            let share = (point - upper).dot(bone) / bone.length_squared();
            share > 0.6 && point.distance(upper + bone * share) < shank.thick[0]
        })
    }
}

#[cfg(test)]
mod tests;
