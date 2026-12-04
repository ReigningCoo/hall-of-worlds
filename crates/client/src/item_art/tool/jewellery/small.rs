//! Jewellery's small tools, each 1 × 1 and lying corner to corner: the
//! Pliers (two iron arms crossed at a rivet, round-nosed jaws), the Blowpipe
//! (a brass tube bent near its tip, a bone mouthpiece), the Graver (two
//! gravers with mushroom handles beside a pitch bowl) and the Burnisher (a
//! bright curved steel blade in a beech handle, and a pusher).

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

use crate::item_art::ranged::model::{Model, Stuff};

use super::super::woodwork::turned;

pub(super) fn pliers() -> Model {
    let mut model = Model::default();
    // Each arm: a handle from the rivet down and out, a jaw up and in,
    // the second behind the first.
    for (side, z) in [(1.0f32, 2.0), (-1.0, -2.0)] {
        model.tube(
            Stuff::Main,
            &[
                (Vec3::new(side * 18.0, -95.0, z), 4.0),
                (Vec3::new(side * 10.0, -40.0, z), 4.5),
                (Vec3::new(side * -3.0, 0.0, z), 5.0),
                (Vec3::new(side * -4.0, 30.0, z), 3.5),
                (Vec3::new(side * -1.5, 48.0, z), 1.5),
            ],
        );
    }
    // The rivet.
    model.bar(
        Stuff::Main,
        Vec3::new(0.0, 0.0, -6.0),
        Vec3::new(0.0, 0.0, 6.0),
        6.0,
    );
    turned(model, -FRAC_PI_4)
}

pub(super) fn blowpipe() -> Model {
    let mut model = Model::default();
    // The bone mouthpiece, the tube, and the bend down to a fine tip.
    model.rod(
        Stuff::Light,
        &[(Vec2::new(0.0, -90.0), 5.0), (Vec2::new(0.0, -65.0), 4.0)],
    );
    model.rod(
        Stuff::Metal,
        &[
            (Vec2::new(0.0, -66.0), 3.5),
            (Vec2::new(0.0, 60.0), 3.0),
            (Vec2::new(4.0, 72.0), 2.6),
            (Vec2::new(16.0, 80.0), 2.0),
            (Vec2::new(30.0, 82.0), 1.2),
        ],
    );
    // The bulb that catches the breath's wet, a little way along.
    model.ball(
        Stuff::Metal,
        Vec3::new(0.0, 10.0, 0.0),
        Vec3::new(7.0, 12.0, 7.0),
    );
    turned(model, -FRAC_PI_4)
}

pub(super) fn graver() -> Model {
    let mut model = Model::default();
    // Two gravers: a mushroom handle, a square steel shank, a slanted point.
    for (x, length) in [(-22.0f32, 80.0f32), (0.0, 70.0)] {
        model.ball(
            Stuff::String,
            Vec3::new(x, -40.0, 0.0),
            Vec3::new(11.0, 9.0, 11.0),
        );
        model.slab(
            Stuff::Main,
            &[
                (Vec2::new(x, -34.0), 2.5, 2.5),
                (Vec2::new(x, -34.0 + length), 2.0, 2.0),
                (Vec2::new(x + 1.5, -26.0 + length), 0.4, 0.8),
            ],
        );
    }
    // The pitch bowl the work is held in: an iron bowl of black pitch.
    model.ball(
        Stuff::Second,
        Vec3::new(38.0, -30.0, 0.0),
        Vec3::new(22.0, 14.0, 22.0),
    );
    model.ball(
        Stuff::Dark,
        Vec3::new(38.0, -20.0, 0.0),
        Vec3::new(18.0, 8.0, 18.0),
    );
    turned(model, -FRAC_PI_4)
}

pub(super) fn burnisher() -> Model {
    let mut model = Model::default();
    // The burnisher: a beech handle with a brass ferrule, a curved blade.
    model.rod(
        Stuff::String,
        &[(Vec2::new(0.0, -90.0), 6.0), (Vec2::new(0.0, -20.0), 7.0)],
    );
    model.rod(
        Stuff::Metal,
        &[(Vec2::new(0.0, -22.0), 7.5), (Vec2::new(0.0, -12.0), 7.0)],
    );
    model.slab(
        Stuff::Main,
        &[
            (Vec2::new(0.0, -12.0), 3.0, 3.0),
            (Vec2::new(2.0, 30.0), 4.0, 3.0),
            (Vec2::new(8.0, 60.0), 3.0, 2.5),
            (Vec2::new(16.0, 78.0), 0.6, 1.2),
        ],
    );
    // A pusher beside it: a mushroom handle and a short square bar.
    model.ball(
        Stuff::String,
        Vec3::new(-30.0, -40.0, 0.0),
        Vec3::new(10.0, 8.0, 10.0),
    );
    model.slab(
        Stuff::Main,
        &[
            (Vec2::new(-30.0, -34.0), 2.5, 2.5),
            (Vec2::new(-30.0, 10.0), 2.5, 2.5),
        ],
    );
    turned(model, -FRAC_PI_4)
}
