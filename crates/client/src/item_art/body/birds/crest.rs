//! What stands on a bird's head: an owl's tufts of feathers and a guineafowl's horny
//! casque.

use bevy::prelude::*;
use shared::body::{HeadShape, Layout, Side};
use shared::creature::CreatureKind;

use super::super::{HeadAxes, Shaped, Triangle, crown, tube};

const CASQUE: [u8; 3] = [176, 122, 74];

/// Broad at their feet over the eyes, out, up and back to a point.
pub(super) fn tufts(layout: &Layout, shape: &HeadShape) -> Vec<Triangle> {
    let mut triangles = Vec::new();
    let long = layout.parts.ears as f32;
    if long <= 0.0 {
        return triangles;
    }
    let axes = HeadAxes::of(layout, shape);
    let skull = crown(shape);
    let (along, top, half) = (skull.along as f32, skull.back as f32, skull.half as f32);
    for side in Side::BOTH {
        let out = side.sign() as f32;
        let at = |forward: f32, up: f32, across: f32| {
            axes.at(along + forward * long, top * 0.8 + up * long, out * across)
        };
        let path = [
            (at(0.5, -0.1, half * 0.58), long * 0.42),
            (at(0.4, 0.55, half * 0.74), long * 0.3),
            (at(0.1, 1.55, half * 0.96), long * 0.03),
        ];
        tube(&mut triangles, &path, Vec3::X);
    }
    triangles
}

/// Whether what the layout calls a comb is a casque.
pub(in crate::item_art::body) fn has_casque(layout: &Layout) -> bool {
    layout.parts.animal == Some(CreatureKind::Guineafowl)
}

pub(super) fn casque(details: &mut Shaped, layout: &Layout, shape: &HeadShape) {
    let tall = layout.parts.comb as f32;
    if tall <= 0.0 || !has_casque(layout) {
        return;
    }
    let axes = HeadAxes::of(layout, shape);
    let skull = crown(shape);
    let (along, top) = (skull.along as f32, skull.back as f32);
    let path = [
        (
            axes.at(along + tall * 0.2, top - tall * 0.3, 0.0),
            tall * 0.42,
        ),
        (axes.at(along, top + tall * 0.45, 0.0), tall * 0.27),
        (axes.at(along - tall * 0.35, top + tall, 0.0), tall * 0.07),
    ];
    let mut horn = Vec::new();
    tube(&mut horn, &path, Vec3::X);
    details.add_smooth(horn);
    details.paint(CASQUE);
}
