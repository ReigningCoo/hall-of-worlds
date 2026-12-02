//! The Drawknife: a long steel blade across the picture, its edge towards
//! the viewer's side (down), with a tang bent down at each end into a round
//! beech handle, ringed with iron where it meets it.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// Half the blade's length, and how deep it is.
const HALF: f32 = 160.0;
const DEEP: f32 = 34.0;

pub(super) fn drawknife() -> Model {
    let mut model = Model::default();
    // The blade: a back along the top, narrowing to its edge below.
    let blade = [
        Vec2::new(-HALF, 20.0),
        Vec2::new(HALF, 20.0),
        Vec2::new(HALF - 8.0, 20.0 - DEEP),
        Vec2::new(-HALF + 8.0, 20.0 - DEEP),
    ];
    model.plate(Stuff::Main, &blade, 3.0);
    for side in [-1.0f32, 1.0] {
        // The tang, bent down and out from the blade's end.
        let from = Vec2::new(side * (HALF - 4.0), 10.0);
        let bend = Vec2::new(side * (HALF + 14.0), -10.0);
        model.rod(Stuff::Metal, &[(from, 5.0), (bend, 5.0)]);
        // The ferrule and the handle, going down and a little out.
        let foot = Vec2::new(side * (HALF + 40.0), -130.0);
        let ferrule = bend + (foot - bend) * 0.12;
        model.rod(Stuff::Metal, &[(bend, 11.0), (ferrule, 11.0)]);
        model.rod(
            Stuff::Second,
            &[
                (ferrule, 12.0),
                (bend + (foot - bend) * 0.55, 15.0),
                (foot, 13.0),
            ],
        );
    }
    model
}
