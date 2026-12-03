//! What stands by a Forge besides its Anvil: the Slack Tub (oak staves in
//! iron hoops, water to the brim) and the Grindstone (a sandstone wheel on
//! an iron axle with a crank, in an oak frame over its trough).

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// The Slack Tub: about 600 mm across and 450 high.
pub(super) fn slack_tub(model: &mut Model) {
    model.tube(
        Stuff::Second,
        &[
            (Vec3::new(0.0, 0.0, 0.0), 270.0),
            (Vec3::new(0.0, 450.0, 0.0), 300.0),
        ],
    );
    // Two hoops round it.
    for (y, radius) in [(60.0, 277.0), (380.0, 296.0)] {
        model.tube(
            Stuff::Main,
            &[
                (Vec3::new(0.0, y - 12.0, 0.0), radius),
                (Vec3::new(0.0, y + 12.0, 0.0), radius + 1.0),
            ],
        );
    }
    // The water, just under the rim.
    model.tube(
        Stuff::Leather,
        &[
            (Vec3::new(0.0, 440.0, 0.0), 278.0),
            (Vec3::new(0.0, 453.0, 0.0), 278.0),
        ],
    );
}

/// The Grindstone: a wheel 500 mm across on its frame, about 760 high.
pub(super) fn grindstone(model: &mut Model) {
    let axle = 500.0;
    // The wheel, facing the front.
    model.tube(
        Stuff::Light,
        &[
            (Vec3::new(0.0, axle, -40.0), 250.0),
            (Vec3::new(0.0, axle, 40.0), 250.0),
        ],
    );
    // The trough under it, on four legs.
    model.block(
        Stuff::Second,
        Vec3::new(0.0, 200.0, 0.0),
        Vec3::new(300.0, 30.0, 110.0),
    );
    for x in [-270.0, 270.0] {
        for z in [-85.0, 85.0] {
            model.block(
                Stuff::Second,
                Vec3::new(x, 85.0, z),
                Vec3::new(22.0, 85.0, 22.0),
            );
        }
    }
    // The uprights either side of the wheel holding its axle.
    for z in [-80.0, 80.0] {
        model.block(
            Stuff::Second,
            Vec3::new(0.0, 380.0, z),
            Vec3::new(28.0, 150.0, 14.0),
        );
    }
    // The axle through it, and the crank on the front.
    model.bar(
        Stuff::Main,
        Vec3::new(0.0, axle, -110.0),
        Vec3::new(0.0, axle, 120.0),
        12.0,
    );
    model.bar(
        Stuff::Main,
        Vec3::new(0.0, axle, 120.0),
        Vec3::new(130.0, axle - 70.0, 120.0),
        10.0,
    );
    model.bar(
        Stuff::Second,
        Vec3::new(130.0, axle - 70.0, 120.0),
        Vec3::new(130.0, axle - 70.0, 210.0),
        16.0,
    );
}
