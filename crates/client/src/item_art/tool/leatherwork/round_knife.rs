//! The Round Knife: a half-moon steel blade, its curved edge down, on a
//! short neck rising from its middle into a round beech handle.

use bevy::prelude::*;
use std::f32::consts::PI;

use crate::item_art::ranged::model::{Model, Stuff};

/// The blade's radius, and how high its back stands over the edge's ends.
const RADIUS: f32 = 70.0;
const BACK: f32 = 18.0;

pub(super) fn round_knife() -> Model {
    let mut model = Model::default();
    // The blade: the half circle's edge below, a straight back above.
    let mut outline: Vec<Vec2> = (0..=16)
        .map(|step| {
            let angle = PI + PI * step as f32 / 16.0;
            Vec2::new(RADIUS * angle.cos(), RADIUS * 0.75 * angle.sin())
        })
        .collect();
    outline.push(Vec2::new(RADIUS * 0.6, BACK));
    outline.push(Vec2::new(-RADIUS * 0.6, BACK));
    model.plate(Stuff::Main, &outline, 2.0);
    // The neck and ferrule.
    model.rod(
        Stuff::Metal,
        &[
            (Vec2::new(0.0, BACK - 4.0), 6.0),
            (Vec2::new(0.0, 45.0), 7.0),
        ],
    );
    model.rod(
        Stuff::Metal,
        &[(Vec2::new(0.0, 45.0), 11.0), (Vec2::new(0.0, 56.0), 11.0)],
    );
    // The handle, rounded at its top.
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(0.0, 56.0), 12.0),
            (Vec2::new(0.0, 100.0), 15.0),
            (Vec2::new(0.0, 130.0), 13.0),
            (Vec2::new(0.0, 138.0), 7.0),
        ],
    );
    model
}
