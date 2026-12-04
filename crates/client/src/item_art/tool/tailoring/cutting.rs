//! The small tools: the Shears (iron spring shears, two blades sprung
//! from one bow at the handle end, its arms wrapped with leather) and the
//! Needle (a bone needle case with a brass cap, a steel needle threaded
//! with wool, and a brass thimble). Both lie corner to corner.

use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, PI};

use crate::item_art::ranged::model::{Model, Stuff};

/// How far each blade is sprung open from the bow, in radians.
const OPEN: f32 = 0.1;

pub(super) fn shears() -> Model {
    let mut model = Model::default();
    // The two blades, each straight along its inner edge, the second
    // mirrored and a little behind, sprung a little apart from the bow.
    for (side, z) in [(1.0f32, 0.0), (-1.0, -5.0)] {
        let outline: Vec<Vec2> = [
            (0.0, 0.0),
            (3.0, 0.0),
            (18.0, 105.0),
            (10.0, 125.0),
            (1.0, 118.0),
        ]
        .map(|(x, y)| Vec2::new(side * x, y))
        .to_vec();
        let mut half = Model::default();
        half.plate(Stuff::Main, &outline, 1.5);
        // The arm up to the bow, wrapped with leather along most of it.
        let arm = side * 10.0;
        half.rod(
            Stuff::Metal,
            &[(Vec2::new(arm, 122.0), 4.0), (Vec2::new(arm, 210.0), 4.0)],
        );
        half.rod(
            Stuff::Leather,
            &[(Vec2::new(arm, 135.0), 6.0), (Vec2::new(arm, 195.0), 6.0)],
        );
        let pivot = Vec3::new(arm, 210.0, z);
        let turn = Quat::from_rotation_z(side * OPEN);
        for (stuff, triangles) in half.triangles.into_iter().enumerate() {
            let moved = (triangles.into_iter()).map(|triangle| {
                triangle.map(|corner| pivot + turn * (corner + Vec3::Z * z - pivot))
            });
            model.triangles[stuff].extend(moved);
        }
    }
    // The bow, a half circle joining the arms.
    let bow: Vec<(Vec2, f32)> = (0..=8)
        .map(|step| {
            let angle = PI - step as f32 / 8.0 * PI;
            (
                Vec2::new(angle.cos() * 10.0, 210.0 + angle.sin() * 16.0),
                4.0,
            )
        })
        .collect();
    model.rod(Stuff::Metal, &bow);
    super::super::woodwork::turned(model, -FRAC_PI_4)
}

pub(super) fn needle() -> Model {
    let mut model = Model::default();
    // The needle case and its cap.
    model.rod(
        Stuff::Light,
        &[(Vec2::new(0.0, 0.0), 6.0), (Vec2::new(0.0, 90.0), 7.0)],
    );
    model.rod(
        Stuff::Metal,
        &[(Vec2::new(0.0, 88.0), 8.0), (Vec2::new(0.0, 104.0), 6.0)],
    );
    // The needle, point down, and its thread.
    model.rod(
        Stuff::Main,
        &[(Vec2::new(22.0, -10.0), 0.4), (Vec2::new(22.0, 85.0), 1.4)],
    );
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(22.0, 82.0), 0.9),
            (Vec2::new(34.0, 100.0), 0.9),
            (Vec2::new(46.0, 84.0), 0.9),
            (Vec2::new(42.0, 40.0), 0.9),
        ],
    );
    // The thimble, standing beside them.
    model.tube(
        Stuff::Metal,
        &[
            (Vec3::new(-28.0, -18.0, 12.0), 11.0),
            (Vec3::new(-28.0, 0.0, 12.0), 10.0),
            (Vec3::new(-28.0, 6.0, 12.0), 6.0),
        ],
    );
    super::super::woodwork::turned(model, -FRAC_PI_4)
}
