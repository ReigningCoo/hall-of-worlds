//! The Stamps: a leather roll laid open with a row of iron tooling stamps
//! standing in it, a round mallet across the front and two little dye pots.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

pub(super) fn stamps() -> Model {
    let mut model = Model::default();
    // The roll, open: a flat strip of leather.
    model.block(
        Stuff::Leather,
        Vec3::new(0.0, 0.0, -6.0),
        Vec3::new(170.0, 55.0, 3.0),
    );
    // Seven stamps of a few lengths, each with a broader working end.
    for n in 0..7 {
        let x = -135.0 + n as f32 * 34.0;
        let top = 30.0 + (n % 3) as f32 * 8.0;
        model.rod(
            Stuff::Metal,
            &[(Vec2::new(x, -40.0), 6.0), (Vec2::new(x, top), 5.0)],
        );
        model.rod(
            Stuff::Metal,
            &[(Vec2::new(x, -48.0), 8.0), (Vec2::new(x, -40.0), 8.0)],
        );
    }
    // The mallet: a round beech head on a short handle.
    model.bar(
        Stuff::Second,
        Vec3::new(70.0, -70.0, 12.0),
        Vec3::new(170.0, -70.0, 12.0),
        7.0,
    );
    model.bar(
        Stuff::Second,
        Vec3::new(40.0, -70.0, 12.0),
        Vec3::new(75.0, -70.0, 12.0),
        22.0,
    );
    // Two dye pots.
    for (x, stuff) in [(-150.0, Stuff::Dark), (-110.0, Stuff::Light)] {
        model.ball(
            Stuff::Second,
            Vec3::new(x, -72.0, 10.0),
            Vec3::new(16.0, 14.0, 16.0),
        );
        model.ball(stuff, Vec3::new(x, -62.0, 14.0), Vec3::new(11.0, 4.0, 11.0));
    }
    model
}
