//! A halfling's feet: broad and long for its size, with hair curling over the instep.
//! Only bare ones: whatever goes on them is made to fit a foot in proportion.

use bevy::prelude::*;
use shared::body::{Layout, People, Role};

use super::super::tube::faces;
use super::{BareFoot, FILLS};
use crate::item_art::body::Triangle;
use crate::item_art::hand::Ends;

/// How long and how broad they are beside a foot in proportion.
pub(super) const LONG: f32 = 1.2;
pub(super) const BROAD: f32 = 1.22;

/// The tufts: how far along the foot, how far across it, and how big, in shares.
const TUFTS: [[f32; 3]; 8] = [
    [0.36, 0.0, 1.0],
    [0.42, -0.42, 0.9],
    [0.42, 0.42, 0.9],
    [0.48, 0.02, 1.0],
    [0.55, -0.34, 0.85],
    [0.55, 0.36, 0.85],
    [0.6, 0.02, 0.9],
    [0.67, 0.12, 0.7],
];

pub(super) fn are_big(layout: &Layout, ends: Ends) -> bool {
    layout.parts.people == People::Halfling && !ends.covered
}

/// The hair on both feet, if they have any and it shows.
pub(in crate::item_art::body) fn feet_hair(layout: &Layout, ends: Ends) -> Vec<Triangle> {
    let legs = layout.limbs().filter(|limb| limb.role == Role::Leg);
    legs.filter(|_| are_big(layout, ends))
        .flat_map(|leg| BareFoot::of(layout, leg, ends).hair())
        .collect()
}

impl BareFoot<'_> {
    fn hair(&self) -> Vec<Triangle> {
        let shape = self.shape();
        let tuft = |[along, across, big]: [f32; 3]| {
            let [wide, top, _] = shape.sides(along);
            let thick = shape.half * 0.36 * big;
            // Down the round of the foot to its sides.
            let high = top * FILLS * (1.0 - across * across * 0.5) - thick * 0.62;
            let root = Vec3::new(self.ankle.x + across * wide, high, shape.along(along));
            let way = Vec3::new(across * 0.7, 0.3, 1.0).normalize();
            let path = [(root, thick), (root + way * thick * 0.7, thick * 0.85)];
            faces::<4>(
                &path,
                Vec3::X,
                root + way * thick * 1.9 - Vec3::Y * thick * 0.3,
            )
        };
        TUFTS.into_iter().flat_map(tuft).collect()
    }
}
