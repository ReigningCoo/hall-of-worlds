//! A people's body, and a taur's upper one: one smooth skin for its trunk, neck,
//! shoulders and the tops of its legs (`skin/person.rs`), with its arms and legs going
//! on from where it is cut across them (`person/cut.rs`, `arm.rs`, `leg.rs`). Everything
//! worn is built on the outline the body's rings and radii give, some of it no more
//! than 1.5 mm off, so the skin never stands out of that (`skin/outline.rs`): muscles
//! are carved into it, not added to it. The arms go on into hands (`hand.rs`) and the
//! legs into feet (`foot.rs`); fingers and toes are only drawn where they show. Heads
//! are as they were, shaded smooth.

use std::cell::RefCell;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::body::{Layout, Limb, Role};

use super::{Shaped, Skin, Triangle, arms, coat_shape, features, humps, limb_of, shell, skin};
use crate::item_art::face_shape::FaceCover;
use crate::item_art::hand::Ends;

mod arm;
pub(super) mod build;
mod cut;
pub(super) mod ear;
mod foot;
mod hand;
pub(super) mod head;
mod leg;
mod oval;
mod tail;
mod tube;
pub(in crate::item_art) mod underwear;

use cut::{Cut, Edge};
use foot::BareFoot;
pub(super) use foot::{feet_hair, horny};
use hand::BareHand;

/// The body but its arms, its arms, which a dressed body bends apart (`build_apart`),
/// and what of it is under its underwear, with a top or not; its hands and feet held and
/// covered like this.
pub(super) fn build_apart(layout: &Layout, top: bool, ends: Ends) -> [Shaped; 3] {
    let (rest, mut arms) = one_skin(layout, ends);
    let (mut rest, underwear) = underwear::split(layout, rest, top);
    let mut smooth = Vec::new();
    coat_shape::fleece(&mut smooth, layout);
    shell::shell(&mut smooth, layout);
    humps::build(&mut smooth, layout);
    if let Some(shape) = skin::beast_shape(layout).filter(|_| !ends.ears_hidden) {
        smooth.extend(super::details::ears(layout, &shape));
    }
    if let Some(ear) = ear::Ear::of(layout).filter(|_| !ends.ears_hidden) {
        rest.add_smooth(super::details::on_both(ear.skin()));
    }
    for limb in layout.limbs() {
        match limb.role {
            Role::Arm | Role::WingArm if skin::has_bones(limb) => {
                match BareHand::of(layout, limb, ends) {
                    Some(hand) => hand.digits(&mut arms),
                    None => {
                        let mut hand = Vec::new();
                        arms::hand(&mut hand, layout, limb);
                        arms.add_smooth(hand);
                    }
                }
            }
            Role::Leg if skin::has_bones(limb) => {
                BareFoot::of(layout, limb, ends).toes(&mut rest, ends.hide_feet(layout));
            }
            // A limb of the body it is changing from or into.
            _ => limb_of(&mut smooth, layout, limb),
        }
    }
    if skin::person_tail(layout).is_none() {
        features::rear(&mut smooth, layout);
    }
    rest.add_smooth(smooth);
    [rest, arms, underwear]
}

/// How many skins are remembered: more than there are peoples, sexes and ages at once.
const REMEMBERED: usize = 64;

thread_local! {
    static SKINS: RefCell<HashMap<(Layout, FaceCover), Trunk>> = RefCell::default();
}

/// The skin of a trunk, neck and the tops of its limbs, and the edge it is cut at for
/// each limb with bones, in turn.
type Trunk = (Shaped, Vec<Vec<Edge>>);

/// `trunk`, remembered: a crowd shares a few bodies, each dressed in its own things,
/// and the skin is most of the work. Its face is apart behind a closed helmet.
fn remembered(layout: &Layout, cover: FaceCover) -> Trunk {
    let key = (*layout, cover);
    SKINS.with_borrow_mut(|skins| {
        // Steps of a shapeshift are bodies of their own, never seen again.
        if skins.len() >= REMEMBERED && !skins.contains_key(&key) {
            skins.clear();
        }
        (skins.entry(key))
            .or_insert_with(|| trunk(layout, cover))
            .clone()
    })
}

fn trunk(layout: &Layout, cover: FaceCover) -> Trunk {
    let (mut skin, _) = Skin::person(layout).surface();
    let edges = (going_on(layout).map(|limb| cut_for(&mut skin, layout, limb))).collect();
    if let Some(shape) = head::shape(layout) {
        head::build(&mut skin, layout, &shape.behind(cover));
    }
    tail::build(&mut skin, layout);
    (skin, edges)
}

/// The skin as it is drawn, but for the limbs going on from it.
pub(super) fn drawn(layout: &Layout) -> Vec<Triangle> {
    remembered(layout, FaceCover::None).0.triangles
}

/// The arms and legs the skin goes on along.
fn going_on(layout: &Layout) -> impl Iterator<Item = &Limb> {
    (layout.limbs()).filter(|limb| {
        skin::has_bones(limb) && matches!(limb.role, Role::Arm | Role::WingArm | Role::Leg)
    })
}

/// The trunk, neck, legs and feet, and the arms and hands going on from it, but for the
/// fingers and toes.
fn one_skin(layout: &Layout, ends: Ends) -> (Shaped, Shaped) {
    let (mut rest, edges) = remembered(&ends.standing(layout), ends.face);
    let mut arms = Shaped::default();
    for (limb, edge) in going_on(layout).zip(edges) {
        if limb.role == Role::Leg {
            leg::build(&mut rest, edge, layout, limb, ends);
        } else {
            let hand = BareHand::of(layout, limb, ends);
            arm::build(&mut arms, edge, layout, limb, hand.as_ref());
        }
    }
    (rest, arms)
}

/// The whole of it.
pub(super) fn build(layout: &Layout) -> Shaped {
    let mut body = Shaped::default();
    for piece in build_apart(layout, false, Ends::default()) {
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
