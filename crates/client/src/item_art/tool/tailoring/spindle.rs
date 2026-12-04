//! The Spindle: a drop spindle, a beech shaft with a clay whorl near its
//! foot and a cop of spun wool wound on it, its yarn rising to a tuft of
//! fibre being drawn out.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

pub(super) fn spindle() -> Model {
    let mut model = Model::default();
    // The shaft, thickest just above the whorl.
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(0.0, -150.0), 2.5),
            (Vec2::new(0.0, -110.0), 5.0),
            (Vec2::new(0.0, 60.0), 4.0),
            (Vec2::new(0.0, 120.0), 2.0),
        ],
    );
    // The whorl, a squat disc.
    model.tube(
        Stuff::Second,
        &[
            (Vec3::new(0.0, -124.0, 0.0), 14.0),
            (Vec3::new(0.0, -118.0, 0.0), 26.0),
            (Vec3::new(0.0, -106.0, 0.0), 22.0),
        ],
    );
    // The cop of yarn.
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(0.0, -100.0), 6.0),
            (Vec2::new(0.0, -80.0), 20.0),
            (Vec2::new(0.0, -20.0), 18.0),
            (Vec2::new(0.0, 20.0), 6.0),
        ],
    );
    // The yarn up from the hook to the fibre.
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(0.0, 120.0), 1.2),
            (Vec2::new(8.0, 150.0), 1.4),
            (Vec2::new(22.0, 175.0), 2.0),
        ],
    );
    model.ball(
        Stuff::Feather,
        Vec3::new(30.0, 195.0, 0.0),
        Vec3::new(24.0, 26.0, 14.0),
    );
    model
}
