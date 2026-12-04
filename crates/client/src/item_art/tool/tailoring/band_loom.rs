//! The Band Loom: a small rigid-heddle loom seen from above, two beech
//! side rails joined by an oak beam at each end, the warp of pale wool
//! running between them through the slotted heddle, a madder red band
//! woven at the front and the shuttle wound with yarn lying across.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// How many warp threads it shows.
const THREADS: usize = 9;
/// The warp's half width, in millimetres.
const WARP: f32 = 56.0;

pub(super) fn band_loom() -> Model {
    let mut model = Model::default();
    for x in [-100.0, 100.0] {
        model.block(
            Stuff::Main,
            Vec3::new(x, 0.0, 0.0),
            Vec3::new(9.0, 150.0, 9.0),
        );
    }
    for y in [-140.0, 140.0] {
        model.bar(
            Stuff::Second,
            Vec3::new(-112.0, y, 10.0),
            Vec3::new(112.0, y, 10.0),
            12.0,
        );
    }
    let xs = (0..THREADS).map(|n| -WARP + n as f32 * 2.0 * WARP / (THREADS - 1) as f32);
    for x in xs.clone() {
        model.bar(
            Stuff::String,
            Vec3::new(x, -140.0, 22.0),
            Vec3::new(x, 140.0, 22.0),
            1.5,
        );
    }
    heddle(&mut model, xs);
    // The band woven so far, over the warp at the front.
    model.block(
        Stuff::Leather,
        Vec3::new(0.0, -85.0, 24.0),
        Vec3::new(WARP + 3.0, 55.0, 2.5),
    );
    // The shuttle, a flat stick wound with yarn, lying across.
    model.block(
        Stuff::Second,
        Vec3::new(0.0, -10.0, 30.0),
        Vec3::new(95.0, 7.0, 2.0),
    );
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(-50.0, -10.0), 9.0),
            (Vec2::new(50.0, -10.0), 9.0),
        ],
    );
    model
}

/// The heddle across the warp: top and bottom bars and a slat between
/// each pair of threads.
fn heddle(model: &mut Model, threads: impl Iterator<Item = f32>) {
    let y = 40.0;
    for dy in [-26.0, 26.0] {
        model.block(
            Stuff::Main,
            Vec3::new(0.0, y + dy, 26.0),
            Vec3::new(92.0, 5.0, 4.0),
        );
    }
    let xs: Vec<f32> = threads.collect();
    for pair in xs.windows(2) {
        model.block(
            Stuff::Main,
            Vec3::new((pair[0] + pair[1]) / 2.0, y, 26.0),
            Vec3::new(2.0, 22.0, 3.0),
        );
    }
}
