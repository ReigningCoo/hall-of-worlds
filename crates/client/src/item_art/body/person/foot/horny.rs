//! What a people's feet end in that is horn, in its own colour: hooves and claws.

use bevy::prelude::*;
use shared::body::{Feet, Layout, Role};

use super::super::super::{Triangle, shank, skin};
use super::super::tube::faces;
use super::BareFoot;
use crate::item_art::hand::Ends;

/// Both feet's; nothing for whoever has a person's, or shoes over them.
pub(in crate::item_art::body) fn horny(layout: &Layout, shod: bool) -> Vec<Triangle> {
    if shod {
        return Vec::new();
    }
    let legs = layout
        .limbs()
        .filter(|limb| limb.role == Role::Leg && skin::has_bones(limb));
    let mut horn = Vec::new();
    for leg in legs {
        let foot = BareFoot::of(layout, leg, Ends::default());
        if layout.parts.feet == Feet::Hooves {
            shank::person_hoof(&mut horn, foot.ankle, foot.radius);
        }
        for toe in foot.clawed() {
            let ((end, thick), way) = (toe.path[2], toe.claw - toe.path[2].0);
            // Curving down from the top of the toe's end.
            let bend = end + way * 0.55 + Vec3::Y * thick * 0.5;
            let path = [(end, thick * 0.8), (bend, thick * 0.5)];
            horn.extend(faces::<4>(&path, Vec3::X, toe.claw));
        }
    }
    horn
}
