//! A dragon's crest: thin spines leaning back along the top of it, tallest over the
//! shoulders.

use bevy::prelude::*;

use super::super::Triangle;
use super::super::details::outwards;
use super::ridge::{On, Place};

/// How tall it is at each place, as a share of `Parts::crest`.
fn height(place: &Place) -> f32 {
    let share = place.share;
    match place.on {
        On::Neck => 0.55 + 0.45 * share,
        On::Back => 1.0 - 0.25 * share,
        On::Tail => 0.75 - 0.5 * share,
    }
}

pub(super) fn build(line: &[Place], crest: f32) -> Vec<Triangle> {
    if crest <= 0.0 {
        return Vec::new();
    }
    line.iter()
        .flat_map(|place| spine(place, crest * height(place)))
        .collect()
}

/// One spine: a blade from its long foot in the skin to a point behind it.
fn spine(place: &Place, tall: f32) -> [Triangle; 4] {
    let (up, ahead) = (place.up, place.ahead);
    let long = place.step * 0.5;
    let foot = place.top - up * tall * 0.15;
    let (front, back) = (foot + ahead * long, foot - ahead * long * 0.7);
    let side = Vec3::X * tall * 0.17;
    // Less on the neck, where leaning far would lay them in the back.
    let lean = if place.on == On::Neck { 0.45 } else { 1.0 };
    let tip = place.top + up * tall - ahead * (long + tall * 0.35) * lean;
    [
        outwards([front, foot + side, tip], side),
        outwards([foot + side, back, tip], side),
        outwards([front, foot - side, tip], -side),
        outwards([foot - side, back, tip], -side),
    ]
}
