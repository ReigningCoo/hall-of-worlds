//! What a Workbench shows in its Axe and Mallet places (never a picture:
//! those items are drawn as the axe or mallet they are): a plain hatchet and
//! a carpenter's mallet, each with its head at the top.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// A hatchet: a straight beech haft, an iron head with its bit to the right.
pub(super) fn hatchet() -> Model {
    let mut model = Model::default();
    model.rod(
        Stuff::Second,
        &[(Vec2::new(0.0, 0.0), 14.0), (Vec2::new(0.0, 360.0), 12.0)],
    );
    let head = [
        Vec2::new(-25.0, 300.0),
        Vec2::new(30.0, 305.0),
        Vec2::new(95.0, 270.0),
        Vec2::new(100.0, 375.0),
        Vec2::new(30.0, 360.0),
        Vec2::new(-25.0, 365.0),
    ];
    model.plate(Stuff::Metal, &head, 12.0);
    model
}

/// A mallet: a round beech handle and a squared head across its top.
pub(super) fn mallet() -> Model {
    let mut model = Model::default();
    model.rod(
        Stuff::Second,
        &[(Vec2::new(0.0, 0.0), 14.0), (Vec2::new(0.0, 260.0), 13.0)],
    );
    model.block(
        Stuff::Second,
        Vec3::new(0.0, 300.0, 0.0),
        Vec3::new(75.0, 45.0, 45.0),
    );
    model
}
