//! Weapons held in a creature's hands on its model (ranged weapons plan PR 3):
//! each built in millimetres as its picture is, then turned and moved so its grip
//! is in the hand. A bow is held upright in the left hand, anything long upright at
//! the side, a coil or net hanging from the hand, anything else pointing forwards
//! and a little down. Pictures leave them out, so a pike never shrinks the body.

use bevy::prelude::*;
use shared::armour::hands::Hand;
use shared::body::{Layout, Role, Side};

use super::Look;
use super::armour::set::Coloured;
use super::hand::{Axes, Grip, Shape};
use super::model::BodyPart;

mod wields;
pub(super) use wields::wields;

/// How a held thing is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hold {
    /// Pointing forwards and a little down, its edge or face downwards.
    Forward,
    /// Standing upright at the side, its front (a bow's back) forwards.
    Upright,
    /// Hanging from the hand, its face to the side.
    Hanging,
    /// A shield on the off arm: its face forwards, its top up, a little in
    /// front of the hand and never through the ground.
    Shield,
}

/// A held thing's model in millimetres, point (or top) along +y: its pieces,
/// where in it the hand holds it, and how.
pub(super) struct Held {
    pub pieces: Coloured,
    pub grip: Vec3,
    pub hold: Hold,
}

/// Whether this look is drawn in a hand rather than worn.
pub(super) fn is_held(look: &Look) -> bool {
    matches!(
        look,
        Look::Blade { .. } | Look::Blunt { .. } | Look::Ranged { .. } | Look::Shield { .. }
    )
}

pub(super) fn held_of(look: &Look) -> Option<Held> {
    match look {
        Look::Blade { blade, quality } => Some(super::blade::held(blade, *quality)),
        Look::Blunt { blunt, quality } => Some(super::blunt::held(blunt, *quality)),
        Look::Ranged { ranged, quality } => Some(super::ranged::held(ranged, *quality)),
        // Slung on the back, not in a hand (`slung_on`).
        Look::Shield { shield, .. } if shield.slung => None,
        Look::Shield { shield, quality } => Some(super::shield::held(shield, *quality)),
        _ => None,
    }
}

/// How this look is held, and whether left when it is the only thing held, without
/// building it as `held_of` does.
fn hold_of(look: &Look) -> Option<(Hold, bool)> {
    match look {
        Look::Blade { blade, .. } => Some((super::blade::hold_of(blade), false)),
        Look::Blunt { blunt, .. } => Some((super::blunt::hold_of(&blunt.form).1, false)),
        Look::Ranged { ranged, .. } => {
            let (_, hold, left) = super::ranged::hold_of(ranged);
            Some((hold, left))
        }
        Look::Shield { shield, .. } => (!shield.slung).then_some((Hold::Shield, true)),
        _ => None,
    }
}

/// What is held among these looks, by hand, and how: the first in the right hand (a
/// lone bow in the left), the second in the other.
pub(super) fn in_hands(worn: &[Look]) -> impl Iterator<Item = (Side, &Look, Hold)> {
    let mut free = vec![Side::Right, Side::Left];
    (worn.iter()).filter_map(move |look| {
        let (hold, left) = hold_of(look)?;
        let wanted = if left { Side::Left } else { Side::Right };
        let at = free.iter().position(|&side| side == wanted).unwrap_or(0);
        let side = (!free.is_empty()).then(|| free.remove(at))?;
        Some((side, look, hold))
    })
}

/// How far a hold is turned: where the model's x (across) and y (along) go.
fn axes(hold: Hold) -> (Vec3, Vec3) {
    match hold {
        Hold::Forward => (
            Vec3::new(0.0, -1.0, -0.45).normalize(),
            Vec3::new(0.0, -0.45, 1.0).normalize(),
        ),
        Hold::Upright | Hold::Hanging => (Vec3::Z, Vec3::Y),
        Hold::Shield => (Vec3::X, Vec3::Y),
    }
}

/// Where a hand gripping like this holds something; and its bone, as a
/// `model::BodyPart` of this body (before a taur's upper body's is added).
fn hand(layout: &Layout, side: Side, grip: Grip) -> Option<(Vec3, u32)> {
    // A birdfolk's wings have hands too.
    let arm = |role| matches!(role, Role::Arm | Role::WingArm);
    let slot = (layout.limbs.iter())
        .position(|limb| limb.is_some_and(|limb| arm(limb.role) && limb.side == side))?;
    let arm = layout.limbs[slot].as_ref()?;
    let joints = layout.joints(arm);
    let last = joints.len().checked_sub(2)?;
    let part = BodyPart::limb(slot, last);
    if let Some(hand) = Hand::of_arm(layout, arm) {
        let axes = Axes::gripping(&hand, grip);
        return Some((Shape::of(&hand, &axes, grip).held_at(&axes), part));
    }
    let [wrist, end] = [last, joints.len() - 1].map(|at| {
        let [x, y, z] = joints[at];
        Vec3::new(x as f32, y as f32, z as f32)
    });
    Some(((wrist + end) / 2.0, part))
}

/// Everything held in these looks, in the hands of this body (a taur's upper
/// body's), in millimetres on it, all together.
#[cfg(test)]
pub(super) fn held_pieces(layout: &Layout, worn: &[Look]) -> Coloured {
    (held_in_hands(layout, worn).into_iter())
        .flat_map(|(pieces, _)| pieces)
        .collect()
}

/// Everything held in these looks, in the hands of this body (a taur's upper
/// body's), in millimetres on it: the first in the right hand (a lone bow in the
/// left), the second in the other; each with the hand's bone (`model::BodyPart`),
/// which it moves with, whole.
pub(super) fn held_in_hands(layout: &Layout, worn: &[Look]) -> Vec<(Coloured, u32)> {
    let (body, first) = match layout.upper_body() {
        Some(upper) => (upper, BodyPart::UPPER),
        None => (*layout, 0),
    };
    let mut hands = Vec::new();
    for (side, look, hold) in in_hands(worn) {
        let Some((held, (middle, bone))) = held_of(look).zip(hand(&body, side, Grip::on(hold)))
        else {
            continue;
        };
        let (across, along) = axes(held.hold);
        let depth = across.cross(along);
        let before = match held.hold {
            // Its grip is behind it.
            Hold::Shield => Vec3::Z * 25.0,
            _ => Vec3::ZERO,
        };
        let place = |point: Vec3| {
            let from = point - held.grip;
            middle + before + across * from.x + along * from.y + depth * from.z
        };
        let mut moved: Coloured = (held.pieces.into_iter())
            .map(|(triangles, material)| {
                (
                    triangles.into_iter().map(|t| t.map(place)).collect(),
                    material,
                )
            })
            .collect();
        if held.hold == Hold::Shield {
            off_the_ground(&mut moved);
        }
        hands.push((moved, first + bone));
    }
    hands
}

/// Raises what is held clear of the ground (y = 0), as a long shield in a
/// hanging hand would reach into it.
fn off_the_ground(pieces: &mut Coloured) {
    let lowest = (pieces
        .iter()
        .flat_map(|(triangles, _)| triangles.iter().flatten()))
    .map(|point| point.y)
    .fold(f32::MAX, f32::min);
    let rise = (CLEAR_OF_THE_GROUND - lowest).max(0.0);
    for point in pieces
        .iter_mut()
        .flat_map(|(triangles, _)| triangles.iter_mut().flatten())
    {
        point.y += rise;
    }
}

/// How far above the ground a held shield's lowest point is kept, in mm.
const CLEAR_OF_THE_GROUND: f32 = 30.0;

#[cfg(test)]
mod tests;
