//! The Last: a carved beech foot, standing on its sole with the toe up the
//! picture: wide at the ball, narrowing at the waist, round at the heel,
//! taller over the instep, with an iron hole plate on top for the jack.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

pub(super) fn last() -> Model {
    let mut model = Model::default();
    // Seen from above, toe up: places along it, its half width, and its
    // half height towards the camera.
    let foot = [
        (Vec2::new(0.0, 0.0), 22.0, 30.0),
        (Vec2::new(0.0, 25.0), 36.0, 42.0),
        (Vec2::new(-2.0, 80.0), 32.0, 46.0),
        (Vec2::new(2.0, 130.0), 38.0, 38.0),
        (Vec2::new(5.0, 175.0), 46.0, 28.0),
        (Vec2::new(2.0, 215.0), 40.0, 20.0),
        (Vec2::new(-4.0, 245.0), 22.0, 14.0),
        (Vec2::new(-6.0, 255.0), 8.0, 8.0),
    ];
    model.slab(Stuff::Second, &foot);
    // The hole plate on top of the heel.
    model.block(
        Stuff::Metal,
        Vec3::new(0.0, 40.0, 44.0),
        Vec3::new(10.0, 14.0, 3.0),
    );
    model
}
