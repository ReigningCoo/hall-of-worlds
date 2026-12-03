//! The smith's hand tools, flat to the picture: Tongs, the Draw Plate with
//! its mandrel, Mail Pliers with a few rings, and Files with a polishing
//! stone.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Tongs: two long reins crossing at a rivet near the top, the jaws closed
/// on nothing.
pub(super) fn tongs(model: &mut Model) {
    for side in [-1.0, 1.0] {
        model.rod(
            Stuff::Main,
            &[
                (at(side * 28.0, 0.0), 8.0),
                (at(side * 16.0, 400.0), 9.0),
                (at(side * 8.0, 540.0), 11.0),
                (at(-side * 12.0, 600.0), 12.0),
                (at(-side * 10.0, 660.0), 11.0),
                (at(side * 2.0, 700.0), 9.0),
            ],
        );
    }
    model.ball(
        Stuff::Metal,
        Vec3::new(0.0, 570.0, 0.0),
        Vec3::new(16.0, 16.0, 16.0),
    );
}

/// The Draw Plate: an iron plate of tapering holes, largest at the top, and
/// a round mandrel beside it.
pub(super) fn draw_plate(model: &mut Model) {
    let outline = [
        at(-45.0, 0.0),
        at(45.0, 0.0),
        at(45.0, 320.0),
        at(-45.0, 320.0),
    ];
    model.plate(Stuff::Main, &outline, 9.0);
    for step in 0..7 {
        let y = 290.0 - step as f32 * 42.0;
        let radius = 13.0 - step as f32 * 1.5;
        model.ball(
            Stuff::Dark,
            Vec3::new(0.0, y, 9.0),
            Vec3::new(radius, radius, 2.0),
        );
    }
    model.rod(
        Stuff::Metal,
        &[(at(85.0, 20.0), 9.0), (at(85.0, 300.0), 5.0)],
    );
}

/// Mail Pliers: a pair of short-jawed pliers, and three rings beside them.
pub(super) fn mail_pliers(model: &mut Model) {
    for side in [-1.0, 1.0] {
        model.rod(
            Stuff::Main,
            &[
                (at(side * 35.0, 0.0), 7.0),
                (at(side * 18.0, 110.0), 8.0),
                (at(-side * 6.0, 150.0), 9.0),
                (at(-side * 3.0, 190.0), 6.0),
            ],
        );
    }
    model.ball(
        Stuff::Metal,
        Vec3::new(0.0, 135.0, 0.0),
        Vec3::new(11.0, 11.0, 11.0),
    );
    for (x, y) in [(70.0, 40.0), (80.0, 80.0), (65.0, 115.0)] {
        model.hoop(Stuff::Metal, Vec3::new(x, y, 0.0), 13.0, 2.5, 2.5);
    }
}

/// Files: a flat file and a half-round one with beech handles, and a
/// polishing stone.
pub(super) fn files(model: &mut Model) {
    for (x, long) in [(-30.0, 330.0), (30.0, 280.0)] {
        model.rod(
            Stuff::Second,
            &[
                (at(x, 0.0), 13.0),
                (at(x, 30.0), 16.0),
                (at(x, 100.0), 12.0),
            ],
        );
        model.slab(
            Stuff::Metal,
            &[
                (at(x, 100.0), 4.0, 12.0),
                (at(x, long - 40.0), 3.5, 10.0),
                (at(x, long), 2.0, 4.0),
            ],
        );
    }
    model.block(
        Stuff::Light,
        Vec3::new(0.0, -50.0, 0.0),
        Vec3::new(55.0, 18.0, 20.0),
    );
}
