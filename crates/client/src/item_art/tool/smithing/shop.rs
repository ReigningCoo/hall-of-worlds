//! The heavier shop tools: the Swage Block (a cast iron block of shaped
//! hollows), the Stakes (a mushroom stake and a T-stake in an oak block, a
//! raising hammer leaning on it) and the Vise (on an oak plank, its screw
//! and tommy bar to the right).

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// The Swage Block: 300 mm square, hollows round its sides and holes
/// through its top.
pub(super) fn swage_block(model: &mut Model) {
    model.block(
        Stuff::Main,
        Vec3::new(0.0, 110.0, 0.0),
        Vec3::new(150.0, 110.0, 150.0),
    );
    // Half-round hollows along the front, from large to small.
    for (x, radius) in [(-95.0, 34.0), (-20.0, 26.0), (45.0, 20.0), (100.0, 14.0)] {
        model.ball(
            Stuff::Dark,
            Vec3::new(x, 110.0, 150.0),
            Vec3::new(radius, radius, 6.0),
        );
    }
    // Holes through the top: round and square.
    for (x, z) in [(-80.0, -70.0), (0.0, -70.0), (80.0, -70.0)] {
        model.ball(
            Stuff::Dark,
            Vec3::new(x, 220.0, z),
            Vec3::new(22.0, 2.0, 22.0),
        );
    }
    for (x, z) in [(-80.0, 40.0), (0.0, 40.0), (80.0, 40.0)] {
        model.block(
            Stuff::Dark,
            Vec3::new(x, 220.5, z),
            Vec3::new(18.0, 1.0, 18.0),
        );
    }
}

/// The Stakes: two stakes standing in an oak block, a raising hammer
/// leaning against it.
pub(super) fn stakes(model: &mut Model) {
    model.block(
        Stuff::Second,
        Vec3::new(0.0, 70.0, 0.0),
        Vec3::new(200.0, 70.0, 100.0),
    );
    // A mushroom stake.
    model.bar(
        Stuff::Main,
        Vec3::new(-90.0, 140.0, 0.0),
        Vec3::new(-90.0, 300.0, 0.0),
        16.0,
    );
    model.ball(
        Stuff::Metal,
        Vec3::new(-90.0, 310.0, 0.0),
        Vec3::new(70.0, 32.0, 70.0),
    );
    // A T-stake, its arm running out to the right.
    model.bar(
        Stuff::Main,
        Vec3::new(40.0, 140.0, 0.0),
        Vec3::new(40.0, 300.0, 0.0),
        16.0,
    );
    model.tube(
        Stuff::Metal,
        &[
            (Vec3::new(-10.0, 310.0, 0.0), 22.0),
            (Vec3::new(120.0, 316.0, 0.0), 18.0),
            (Vec3::new(200.0, 322.0, 0.0), 8.0),
        ],
    );
    // The raising hammer, leaning on the block's front.
    model.bar(
        Stuff::Second,
        Vec3::new(150.0, 0.0, 130.0),
        Vec3::new(200.0, 230.0, 110.0),
        11.0,
    );
    model.block(
        Stuff::Main,
        Vec3::new(203.0, 245.0, 110.0),
        Vec3::new(55.0, 18.0, 18.0),
    );
}

/// The Vise: its body on an oak plank, the fixed jaw on the left, the
/// moving one and its screw to the right.
pub(super) fn vise(model: &mut Model) {
    model.block(
        Stuff::Second,
        Vec3::new(0.0, 25.0, 0.0),
        Vec3::new(270.0, 25.0, 90.0),
    );
    model.block(
        Stuff::Main,
        Vec3::new(-50.0, 95.0, 0.0),
        Vec3::new(130.0, 45.0, 55.0),
    );
    // The jaws, their steel faces meeting.
    for (x, face) in [(-110.0, -78.0), (40.0, 8.0)] {
        model.block(
            Stuff::Main,
            Vec3::new(x, 185.0, 0.0),
            Vec3::new(30.0, 45.0, 60.0),
        );
        model.block(
            Stuff::Metal,
            Vec3::new(face, 205.0, 0.0),
            Vec3::new(4.0, 25.0, 58.0),
        );
    }
    // The screw out to the right, and its tommy bar.
    model.bar(
        Stuff::Metal,
        Vec3::new(70.0, 170.0, 0.0),
        Vec3::new(220.0, 170.0, 0.0),
        11.0,
    );
    model.bar(
        Stuff::Metal,
        Vec3::new(225.0, 95.0, 0.0),
        Vec3::new(225.0, 245.0, 0.0),
        7.0,
    );
    for y in [95.0, 245.0] {
        model.ball(
            Stuff::Metal,
            Vec3::new(225.0, y, 0.0),
            Vec3::new(11.0, 11.0, 11.0),
        );
    }
}
