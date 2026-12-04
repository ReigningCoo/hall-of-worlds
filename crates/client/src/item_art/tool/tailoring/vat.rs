//! The Vat: a round-bellied copper dye pot standing on three iron legs, a
//! rolled rim, ring handles at its sides, full of indigo dye nearly to the
//! rim, an oak stirring stick leaning out of it. Built standing, y up.

use bevy::prelude::*;
use std::f32::consts::TAU;

use crate::item_art::ranged::model::{Model, Stuff};

/// Where the rim is, and its radius, in millimetres.
const RIM: f32 = 260.0;
const RADIUS: f32 = 226.0;

pub(super) fn vat() -> Model {
    let mut model = Model::default();
    model.tube(
        Stuff::Main,
        &[
            (Vec3::new(0.0, 0.0, 0.0), 150.0),
            (Vec3::new(0.0, 50.0, 0.0), 220.0),
            (Vec3::new(0.0, 170.0, 0.0), 240.0),
            (Vec3::new(0.0, RIM - 10.0, 0.0), RADIUS),
        ],
    );
    // The dye, just under the rim.
    model.tube(
        Stuff::Leather,
        &[
            (Vec3::new(0.0, RIM - 12.0, 0.0), RADIUS - 2.0),
            (Vec3::new(0.0, RIM - 6.0, 0.0), RADIUS - 2.0),
        ],
    );
    // The rolled rim, a ring round the mouth.
    let rim: Vec<(Vec3, f32)> = (0..=24)
        .map(|step| {
            let angle = step as f32 / 24.0 * TAU;
            (
                Vec3::new(angle.cos(), 0.0, angle.sin()) * (RADIUS + 4.0) + Vec3::Y * RIM,
                10.0,
            )
        })
        .collect();
    model.tube(Stuff::Main, &rim);
    // Three legs.
    for n in 0..3 {
        let angle = n as f32 / 3.0 * TAU + 0.5;
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        model.bar(
            Stuff::Metal,
            out * 130.0 + Vec3::Y * 20.0,
            out * 170.0 - Vec3::Y * 80.0,
            12.0,
        );
    }
    // Ring handles either side.
    for x in [-1.0f32, 1.0] {
        model.hoop(
            Stuff::Metal,
            Vec3::new(x * 262.0, 200.0, 0.0),
            30.0,
            5.0,
            5.0,
        );
    }
    // The stirring stick, leaning out.
    model.bar(
        Stuff::Second,
        Vec3::new(-40.0, RIM - 60.0, -30.0),
        Vec3::new(150.0, RIM + 200.0, 60.0),
        11.0,
    );
    model
}
