//! A people's body, and a taur's upper one: one smooth skin for its trunk, neck,
//! shoulders and the tops of its legs (`skin/person.rs`), with its arms and legs going
//! on from where it is cut across them (`person/cut.rs`, `arm.rs`, `leg.rs`). Everything
//! worn is built on the outline the body's rings and radii give, some of it no more
//! than 1.5 mm off, so the skin never stands out of that (`skin/outline.rs`): muscles
//! are carved into it, not added to it. Heads, hands and feet are as they were, shaded
//! smooth.

use std::cell::RefCell;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::body::{Layout, Limb, Role};

use super::{Shaped, Skin, arms, coat_shape, features, humps, legs, limb_of, shell, skin};

mod arm;
mod cut;
mod leg;
mod oval;
pub(in crate::item_art) mod underwear;

use cut::{Cut, Edge};

/// The body but its arms, its arms, which a dressed body bends apart (`build_apart`),
/// and what of it is under its underwear, with a top or not.
pub(super) fn build_apart(layout: &Layout, top: bool) -> [Shaped; 3] {
    let (rest, mut arms) = remembered(layout);
    let (mut rest, underwear) = underwear::split(layout, rest, top);
    let mut smooth = Vec::new();
    coat_shape::fleece(&mut smooth, layout);
    shell::shell(&mut smooth, layout);
    humps::build(&mut smooth, layout);
    super::head_of(&mut smooth, layout);
    for limb in layout.limbs() {
        match limb.role {
            Role::Arm | Role::WingArm if skin::has_bones(limb) => {
                let mut hand = Vec::new();
                arms::hand(&mut hand, layout, limb);
                arms.add_smooth(hand);
            }
            Role::Leg if skin::has_bones(limb) => legs::foot(&mut smooth, layout, limb),
            // A limb of the body it is changing from or into.
            _ => limb_of(&mut smooth, layout, limb),
        }
    }
    features::rear(&mut smooth, layout);
    rest.add_smooth(smooth);
    [rest, arms, underwear]
}

/// How many skins are remembered: more than there are peoples, sexes and ages at once.
const REMEMBERED: usize = 64;

thread_local! {
    static SKINS: RefCell<HashMap<Layout, (Shaped, Shaped)>> = RefCell::default();
}

/// `one_skin`, remembered: a crowd shares a few bodies, each dressed in its own things,
/// and the skin is most of the work.
fn remembered(layout: &Layout) -> (Shaped, Shaped) {
    SKINS.with_borrow_mut(|skins| {
        // Steps of a shapeshift are bodies of their own, never seen again.
        if skins.len() >= REMEMBERED && !skins.contains_key(layout) {
            skins.clear();
        }
        (skins.entry(*layout))
            .or_insert_with(|| one_skin(layout))
            .clone()
    })
}

/// The trunk, neck and legs, and the arms going on from it, to the wrists and ankles.
fn one_skin(layout: &Layout) -> (Shaped, Shaped) {
    let (mut rest, _) = Skin::person(layout).surface();
    let mut arms = Shaped::default();
    for limb in layout.limbs().filter(|limb| skin::has_bones(limb)) {
        match limb.role {
            Role::Arm | Role::WingArm => {
                let edge = cut_for(&mut rest, layout, limb);
                arm::build(&mut arms, edge, layout, limb);
            }
            Role::Leg => {
                let edge = cut_for(&mut rest, layout, limb);
                leg::build(&mut rest, edge, layout, limb);
            }
            _ => {}
        }
    }
    (rest, arms)
}

/// The whole of it.
pub(super) fn build(layout: &Layout) -> Shaped {
    let mut body = Shaped::default();
    for piece in build_apart(layout, false) {
        body.triangles.extend(piece.triangles);
        body.normals.extend(piece.normals);
    }
    body
}

/// Cuts the skin across an arm or a leg where the limb's own ovals begin.
fn cut_for(skin: &mut Shaped, layout: &Layout, limb: &Limb) -> Vec<Edge> {
    let (from, to) = skin::upper_bone(layout, limb);
    let (thick, _) = thick(limb, 0);
    let share = skin::cut_share(limb);
    let cut = Cut {
        at: from.lerp(to, share),
        along: (to - from).normalize_or(Vec3::NEG_Y),
        thick,
    };
    cut.off(skin)
}

/// Where an arm's or leg's joints are and how thick it is there.
fn thick(limb: &Limb, bone: usize) -> (f32, f32) {
    let bone = limb.bones[bone].expect("it has its bones");
    (bone.radius as f32, bone.end_radius as f32)
}

#[cfg(test)]
mod tests;
