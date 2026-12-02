//! The Froe: an iron blade at right angles to its handle, for riving. A
//! round beech handle up the picture, through the blade's eye at the top,
//! the blade running out to the right with its edge underneath.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// How long the handle is, and the blade out from it.
const HANDLE: f32 = 360.0;
const BLADE: f32 = 260.0;
const DEEP: f32 = 55.0;

pub(super) fn froe() -> Model {
    let mut model = Model::default();
    // The handle, swelling a little towards its foot.
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(0.0, 0.0), 17.0),
            (Vec2::new(0.0, 60.0), 20.0),
            (Vec2::new(0.0, HANDLE), 15.0),
        ],
    );
    // The blade, a wedge: its back thick on top, its edge thin below.
    let top = HANDLE - 10.0;
    let blade = [
        (Vec2::new(10.0, top - DEEP / 2.0), DEEP / 2.0, 6.0),
        (Vec2::new(BLADE, top - DEEP / 2.0), DEEP / 2.0, 4.0),
    ];
    model.slab(Stuff::Metal, &blade);
    // The eye: a ring of iron round the handle's top.
    model.hoop(
        Stuff::Metal,
        Vec3::new(0.0, top - DEEP / 2.0, 0.0),
        22.0,
        8.0,
        10.0,
    );
    // The handle's end showing over the eye.
    model.ball(
        Stuff::Second,
        Vec3::new(0.0, HANDLE + 4.0, 0.0),
        Vec3::new(15.0, 10.0, 15.0),
    );
    model
}
