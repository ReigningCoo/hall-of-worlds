//! A wyvern's barb (`Parts::barb`): its tail swells into the bulb that holds its venom,
//! and a hooked spike goes on from it.

use bevy::prelude::*;
use shared::body::Layout;
use shared::sheet::DragonColours;

use super::super::Shaped;
use super::super::details::shade;
use super::super::ovals::{Oval, through};
use super::super::reptiles::TailLine;

/// Along it from where it leaves the tail, how far up, and how thick it is, in its length.
type Rings = &'static [[f32; 3]];
const BULB: Rings = &[
    [-0.12, 0.0, 0.05],
    [0.06, 0.02, 0.12],
    [0.24, 0.045, 0.155],
    [0.42, 0.06, 0.12],
    [0.52, 0.065, 0.075],
];
const SPIKE: Rings = &[
    [0.47, 0.065, 0.085],
    [0.66, 0.085, 0.06],
    [0.86, 0.07, 0.034],
    [1.0, 0.02, 0.004],
];
const CORNERS: usize = 7;
/// Where on the tail it begins: a little before it thins to nothing.
const LEAVES: f32 = 0.96;

pub(super) fn build(details: &mut Shaped, layout: &Layout, colours: &DragonColours) {
    let long = layout.parts.barb as f32;
    let Some(line) = TailLine::of(layout).filter(|_| long > 0.0) else {
        return;
    };
    let end = line.oval(LEAVES);
    // Off the ground, however low the tail lies there.
    let low = Vec3::Y * long * 0.12;
    let tube = |rings: Rings| {
        let ovals: Vec<Oval> = (rings.iter())
            .map(|&[along, up, thick]| {
                let at = end.at + end.along * along * long + low + Vec3::Y * up * long;
                Oval::new(at, end.along, Vec3::Y, thick * long, thick * long)
            })
            .collect();
        through(&ovals, CORNERS, None, [true, true])
    };
    details.add_shaped(tube(BULB));
    details.paint(shade(colours.hide, 0.8));
    details.add_shaped(tube(SPIKE));
    details.paint(colours.claws);
}
