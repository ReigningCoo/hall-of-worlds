//! Pottery's tools: the Wedging Wire (a steel wire between two beech
//! toggles, coiled up between them, lying corner to corner), the Turning
//! Tool (a beech handle with a brass ferrule and a steel loop, and beside it
//! a double-ended one with a loop at each end) and the Glaze Mop (a round
//! mop of hair bound to a beech handle, wet with celadon glaze at its tip).

use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, TAU};

use super::super::woodwork::turned;
use crate::item_art::ranged::model::{Model, Stuff};

/// The wire's half thickness.
const WIRE: f32 = 1.2;

pub(super) fn wedging_wire() -> Model {
    let mut model = Model::default();
    // The two toggles, short beech dowels at either end, across the wire.
    for y in [-60.0f32, 60.0] {
        model.rod(
            Stuff::String,
            &[(Vec2::new(-22.0, y), 6.0), (Vec2::new(22.0, y), 6.0)],
        );
    }
    // The wire coiled between them: three loops, a little apart.
    for (n, radius) in [24.0f32, 21.0, 18.0].into_iter().enumerate() {
        let centre = Vec3::new(n as f32 * 3.0 - 3.0, 0.0, n as f32 * 1.5);
        model.hoop(Stuff::Main, centre, radius, WIRE, WIRE);
    }
    // Its ends from the coil to each toggle's middle.
    model.rod(
        Stuff::Main,
        &[(Vec2::new(-3.0, 24.0), WIRE), (Vec2::new(0.0, 54.0), WIRE)],
    );
    model.rod(
        Stuff::Main,
        &[(Vec2::new(0.0, -54.0), WIRE), (Vec2::new(3.0, -18.0), WIRE)],
    );
    turned(model, -FRAC_PI_4)
}

/// A flat steel loop in the picture's plane, from the shank at `foot` out
/// to a rounded end `long` further on (up, or down when `up` is -1),
/// `wide` across.
fn trimming_loop(model: &mut Model, foot: Vec2, long: f32, wide: f32, up: f32) {
    let path: Vec<(Vec2, f32, f32)> = (0..=12)
        .map(|step| {
            let angle = step as f32 / 12.0 * TAU / 2.0;
            let across = -angle.cos() * wide / 2.0;
            let along = angle.sin() * long;
            (foot + Vec2::new(across, along * up), 1.2, 4.0)
        })
        .collect();
    model.slab(Stuff::Main, &path);
}

pub(super) fn turning_tool() -> Model {
    let mut model = Model::default();
    // The first: a handle, a brass ferrule, a loop at its end.
    let x = -22.0;
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(x, 0.0), 6.0),
            (Vec2::new(x, 60.0), 7.0),
            (Vec2::new(x, 120.0), 6.0),
        ],
    );
    model.rod(
        Stuff::Metal,
        &[(Vec2::new(x, 120.0), 6.5), (Vec2::new(x, 132.0), 6.0)],
    );
    model.rod(
        Stuff::Main,
        &[(Vec2::new(x, 132.0), 2.5), (Vec2::new(x, 150.0), 2.0)],
    );
    trimming_loop(&mut model, Vec2::new(x, 150.0), 30.0, 20.0, 1.0);
    // The second, double-ended: a loop either end of a shorter handle.
    let x = 20.0;
    model.rod(
        Stuff::String,
        &[(Vec2::new(x, 40.0), 5.5), (Vec2::new(x, 130.0), 5.5)],
    );
    for (end, up) in [(40.0f32, -1.0f32), (130.0, 1.0)] {
        model.rod(
            Stuff::Metal,
            &[
                (Vec2::new(x, end), 6.0),
                (Vec2::new(x, end + up * 8.0), 5.5),
            ],
        );
        trimming_loop(&mut model, Vec2::new(x, end + up * 8.0), 24.0, 14.0, up);
    }
    model
}

pub(super) fn glaze_mop() -> Model {
    let mut model = Model::default();
    // The handle, then the binding round the hair's root.
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(0.0, 0.0), 5.0),
            (Vec2::new(0.0, 150.0), 6.0),
            (Vec2::new(0.0, 165.0), 7.0),
        ],
    );
    model.rod(
        Stuff::Dark,
        &[(Vec2::new(0.0, 160.0), 9.0), (Vec2::new(0.0, 180.0), 10.0)],
    );
    // The round mop of hair, and glaze on its tip.
    model.ball(
        Stuff::Feather,
        Vec3::new(0.0, 215.0, 0.0),
        Vec3::new(24.0, 40.0, 24.0),
    );
    model.ball(
        Stuff::Light,
        Vec3::new(0.0, 238.0, 0.0),
        Vec3::new(20.0, 20.0, 20.0),
    );
    model
}
