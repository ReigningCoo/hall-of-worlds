//! The Chisel: a wood chisel lying corner to corner, its edge at the lower
//! left: a flat steel blade bevelled to its edge, a bolster, an iron ferrule
//! and a beech handle swelling and rounded at its end.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

use crate::item_art::ranged::model::{Model, Stuff};

/// How long the blade and handle are, and how wide the blade.
const BLADE: f32 = 130.0;
const HANDLE: f32 = 120.0;
const WIDE: f32 = 26.0;

pub(super) fn chisel() -> Model {
    let mut model = Model::default();
    // The blade: flat, its edge at y = 0 bevelled thinner.
    model.slab(
        Stuff::Main,
        &[
            (Vec2::new(0.0, 0.0), WIDE / 2.0, 1.0),
            (Vec2::new(0.0, 25.0), WIDE / 2.0, 3.5),
            (Vec2::new(0.0, BLADE - 10.0), WIDE / 2.0 - 2.0, 3.5),
            (Vec2::new(0.0, BLADE), 6.0, 5.0),
        ],
    );
    // The bolster and ferrule.
    model.rod(
        Stuff::Metal,
        &[
            (Vec2::new(0.0, BLADE - 2.0), 9.0),
            (Vec2::new(0.0, BLADE + 18.0), 13.0),
        ],
    );
    // The handle.
    let start = BLADE + 18.0;
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(0.0, start), 13.0),
            (Vec2::new(0.0, start + HANDLE * 0.6), 18.0),
            (Vec2::new(0.0, start + HANDLE - 8.0), 16.0),
            (Vec2::new(0.0, start + HANDLE), 9.0),
        ],
    );
    // Lying corner to corner, its edge at the lower left.
    super::turned(model, -FRAC_PI_4)
}
