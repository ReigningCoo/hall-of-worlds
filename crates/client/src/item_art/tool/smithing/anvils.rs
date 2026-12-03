//! The Anvil (a London-pattern one: a broad foot, a waist, the body with
//! its steel face, the horn to the left, the heel with its hardy hole to the
//! right) and the Small Anvil (a stake anvil set in a wooden block).

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// The full Anvil, about 480 mm from horn to heel.
pub(super) fn anvil(model: &mut Model) {
    // The foot, its four feet spread a little.
    model.block(
        Stuff::Main,
        Vec3::new(20.0, 35.0, 0.0),
        Vec3::new(130.0, 35.0, 85.0),
    );
    // The waist, narrower.
    model.block(
        Stuff::Main,
        Vec3::new(20.0, 105.0, 0.0),
        Vec3::new(75.0, 35.0, 45.0),
    );
    // The body, and its steel face on top.
    model.block(
        Stuff::Main,
        Vec3::new(40.0, 170.0, 0.0),
        Vec3::new(150.0, 30.0, 55.0),
    );
    model.block(
        Stuff::Metal,
        Vec3::new(55.0, 205.0, 0.0),
        Vec3::new(135.0, 5.0, 52.0),
    );
    // The horn, tapering to a point.
    model.tube(
        Stuff::Main,
        &[
            (Vec3::new(-110.0, 178.0, 0.0), 42.0),
            (Vec3::new(-180.0, 186.0, 0.0), 30.0),
            (Vec3::new(-250.0, 196.0, 0.0), 14.0),
            (Vec3::new(-290.0, 202.0, 0.0), 2.0),
        ],
    );
    // The hardy and pritchel holes in the heel.
    for (x, half) in [(160.0, 12.0), (125.0, 6.0)] {
        model.block(
            Stuff::Dark,
            Vec3::new(x, 210.5, 0.0),
            Vec3::new(half, 1.0, half),
        );
    }
}

/// The Small Anvil: a stake anvil with a short horn, set in an oak block.
pub(super) fn small_anvil(model: &mut Model) {
    model.block(
        Stuff::Second,
        Vec3::new(0.0, 55.0, 0.0),
        Vec3::new(110.0, 55.0, 85.0),
    );
    // Its iron band.
    model.block(
        Stuff::Main,
        Vec3::new(0.0, 85.0, 0.0),
        Vec3::new(112.0, 8.0, 87.0),
    );
    // The head, and its face.
    model.block(
        Stuff::Main,
        Vec3::new(15.0, 135.0, 0.0),
        Vec3::new(75.0, 25.0, 40.0),
    );
    model.block(
        Stuff::Metal,
        Vec3::new(20.0, 162.0, 0.0),
        Vec3::new(68.0, 3.0, 37.0),
    );
    model.tube(
        Stuff::Main,
        &[
            (Vec3::new(-60.0, 140.0, 0.0), 24.0),
            (Vec3::new(-110.0, 148.0, 0.0), 12.0),
            (Vec3::new(-140.0, 152.0, 0.0), 2.0),
        ],
    );
}
