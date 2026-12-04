//! The Cards: a pair of beech paddles side by side, each faced with a pad
//! of leather set with rows of fine iron wire teeth, their handles out to
//! the sides; a tuft of carded wool on one.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// A paddle's half width and half height, in millimetres.
const HALF: Vec2 = Vec2::new(60.0, 55.0);

pub(super) fn cards() -> Model {
    let mut model = Model::default();
    for side in [-1.0f32, 1.0] {
        let centre = Vec2::new(side * (HALF.x + 8.0), 0.0);
        paddle(&mut model, centre, side);
    }
    // A tuft of wool lying across the right-hand card.
    model.ball(
        Stuff::Feather,
        Vec3::new(HALF.x + 8.0, 4.0, 24.0),
        Vec3::new(38.0, 22.0, 9.0),
    );
    model
}

/// One card: the board, its handle pointing out on `side`, the leather
/// pad and its rows of teeth.
fn paddle(model: &mut Model, centre: Vec2, side: f32) {
    model.block(Stuff::Main, centre.extend(0.0), HALF.extend(6.0));
    let root = centre + Vec2::new(side * HALF.x, 0.0);
    model.rod(
        Stuff::Main,
        &[
            (root - Vec2::new(side * 4.0, 0.0), 9.0),
            (root + Vec2::new(side * 30.0, 0.0), 8.0),
            (root + Vec2::new(side * 70.0, 0.0), 10.0),
            (root + Vec2::new(side * 74.0, 0.0), 6.0),
        ],
    );
    let pad = HALF - Vec2::splat(6.0);
    model.block(Stuff::Leather, centre.extend(8.0), pad.extend(2.0));
    // The teeth as rows of fine wire, each row a thin ridge.
    for row in 0..9 {
        let y = -pad.y + 6.0 + row as f32 * (2.0 * pad.y - 12.0) / 8.0;
        model.block(
            Stuff::Metal,
            Vec3::new(centre.x, y, 12.0),
            Vec3::new(pad.x - 4.0, 1.5, 2.5),
        );
    }
}
