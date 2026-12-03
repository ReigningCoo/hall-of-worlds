//! The Awl: a pear-shaped beech haft, an iron ferrule, and a long steel
//! blade narrowing to a diamond point, lying corner to corner with the
//! point at the lower left; two needles beside it.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

use crate::item_art::ranged::model::{Model, Stuff};

pub(super) fn awl() -> Model {
    let mut model = Model::default();
    // The blade, round then a diamond point.
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(0.0, 0.0), 0.8),
            (Vec2::new(0.0, 18.0), 3.0),
            (Vec2::new(0.0, 80.0), 3.5),
        ],
    );
    model.rod(
        Stuff::Metal,
        &[(Vec2::new(0.0, 78.0), 8.0), (Vec2::new(0.0, 92.0), 9.0)],
    );
    // The haft, swelling into a pear.
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(0.0, 92.0), 9.0),
            (Vec2::new(0.0, 125.0), 18.0),
            (Vec2::new(0.0, 150.0), 16.0),
            (Vec2::new(0.0, 160.0), 6.0),
        ],
    );
    // Two needles alongside.
    for x in [26.0, 36.0] {
        model.rod(
            Stuff::Main,
            &[(Vec2::new(x, 20.0), 0.8), (Vec2::new(x, 110.0), 1.6)],
        );
    }
    super::super::woodwork::turned(model, -FRAC_PI_4)
}
