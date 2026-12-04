//! The Jeweller's Hammer (1 × 2): a small planishing hammer, its steel head
//! across the top of a beech handle with one flat face and one domed, and
//! beside it the steel ring mandrel it sizes bands on, tapering up from a
//! wooden handle and marked along its length.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

pub(super) fn hammer() -> Model {
    let mut model = Model::default();
    // The handle, swelling a little towards the grip's end.
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(-22.0, 0.0), 7.0),
            (Vec2::new(-22.0, 60.0), 8.0),
            (Vec2::new(-22.0, 215.0), 6.0),
        ],
    );
    // The head across its top: a flat face to the left, a domed one right.
    let head = 222.0;
    model.tube(
        Stuff::Main,
        &[
            (Vec3::new(-58.0, head, 0.0), 10.0),
            (Vec3::new(-50.0, head, 0.0), 11.0),
            (Vec3::new(5.0, head, 0.0), 10.0),
            (Vec3::new(14.0, head, 0.0), 8.0),
        ],
    );
    model.ball(
        Stuff::Main,
        Vec3::new(14.0, head, 0.0),
        Vec3::new(7.0, 8.0, 8.0),
    );
    // The mandrel: a wooden handle, then a long steel cone.
    model.rod(
        Stuff::String,
        &[(Vec2::new(28.0, 0.0), 9.0), (Vec2::new(28.0, 70.0), 9.0)],
    );
    model.rod(
        Stuff::Main,
        &[(Vec2::new(28.0, 70.0), 12.0), (Vec2::new(28.0, 290.0), 5.0)],
    );
    // Its size marks, dark rings round it.
    for step in 0..5 {
        let y = 100.0 + step as f32 * 40.0;
        let radius = 12.0 - (y - 70.0) / 220.0 * 7.0 + 0.4;
        model.rod(
            Stuff::Dark,
            &[
                (Vec2::new(28.0, y), radius),
                (Vec2::new(28.0, y + 2.0), radius),
            ],
        );
    }
    model
}
