//! Found's tools: the smith's Crucible (a three-cornered clay pot with a lid
//! leaning on it, scorched at the foot) and the Moulds (two halves of a
//! stone mould lying open, an axe head's hollow cut in each).

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// The Crucible: about 220 mm high, wider at the mouth.
pub(super) fn crucible(model: &mut Model) {
    model.tube(
        Stuff::Dark,
        &[
            (Vec3::new(0.0, 0.0, 0.0), 55.0),
            (Vec3::new(0.0, 40.0, 0.0), 68.0),
        ],
    );
    model.tube(
        Stuff::Leather,
        &[
            (Vec3::new(0.0, 40.0, 0.0), 68.0),
            (Vec3::new(0.0, 210.0, 0.0), 100.0),
            (Vec3::new(0.0, 222.0, 0.0), 96.0),
        ],
    );
    // The dark inside showing at the mouth.
    model.tube(
        Stuff::Dark,
        &[
            (Vec3::new(0.0, 219.0, 0.0), 80.0),
            (Vec3::new(0.0, 224.0, 0.0), 80.0),
        ],
    );
    // The lid, leaning against its side.
    model.tube(
        Stuff::Leather,
        &[
            (Vec3::new(125.0, 10.0, 30.0), 70.0),
            (Vec3::new(140.0, 12.0, 30.0), 70.0),
        ],
    );
}

/// The Moulds: two stone halves 200 × 260 mm lying side by side, open.
pub(super) fn moulds(model: &mut Model) {
    for side in [-1.0, 1.0] {
        let x = side * 115.0;
        model.block(
            Stuff::Light,
            Vec3::new(x, 40.0, 0.0),
            Vec3::new(100.0, 40.0, 130.0),
        );
        // The hollow: an axe head's blade towards the front, its socket
        // behind, and the pouring channel to the back edge.
        model.block(
            Stuff::Dark,
            Vec3::new(x, 80.5, 40.0),
            Vec3::new(55.0, 1.0, 45.0),
        );
        model.block(
            Stuff::Dark,
            Vec3::new(x, 80.5, -30.0),
            Vec3::new(25.0, 1.0, 30.0),
        );
        model.block(
            Stuff::Dark,
            Vec3::new(x, 80.5, -95.0),
            Vec3::new(8.0, 1.0, 35.0),
        );
    }
}
