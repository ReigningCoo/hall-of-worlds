//! The Saw: a hand saw, its toe down and its grip up. A steel blade with a
//! straight toothed edge on the left and its back tapering to the toe, a
//! closed beech grip over its heel with a dark hand hole, and two rivets.

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

/// How long the blade is, toe to heel, and how deep at each end.
const BLADE: f32 = 520.0;
const TOE_DEEP: f32 = 55.0;
const HEEL_DEEP: f32 = 120.0;
/// How many teeth, and how tall.
const TEETH: usize = 26;
const TOOTH: f32 = 6.0;

pub(super) fn saw() -> Model {
    let mut model = Model::default();
    let edge = -50.0;
    // The blade: up the toothed edge, across the heel, down the back.
    let mut outline: Vec<Vec2> = (0..=TEETH)
        .flat_map(|tooth| {
            let y = tooth as f32 / TEETH as f32 * BLADE;
            let point = Vec2::new(edge, y);
            match tooth < TEETH {
                true => vec![point, point + Vec2::new(-TOOTH, BLADE / TEETH as f32 / 2.0)],
                false => vec![point],
            }
        })
        .collect();
    outline.push(Vec2::new(edge + HEEL_DEEP, BLADE));
    outline.push(Vec2::new(edge + TOE_DEEP, 0.0));
    model.plate(Stuff::Main, &outline, 1.0);
    // The grip: a closed handle over the heel, its hand hole dark.
    let grip = [
        Vec2::new(edge - 6.0, BLADE - 70.0),
        Vec2::new(edge + HEEL_DEEP + 10.0, BLADE - 70.0),
        Vec2::new(edge + HEEL_DEEP + 25.0, BLADE + 40.0),
        Vec2::new(edge + HEEL_DEEP, BLADE + 110.0),
        Vec2::new(edge + 10.0, BLADE + 115.0),
        Vec2::new(edge - 12.0, BLADE + 60.0),
    ];
    model.plate(Stuff::Second, &grip, 12.0);
    let hole = [
        Vec2::new(edge + 25.0, BLADE + 15.0),
        Vec2::new(edge + HEEL_DEEP - 20.0, BLADE + 15.0),
        Vec2::new(edge + HEEL_DEEP - 25.0, BLADE + 85.0),
        Vec2::new(edge + 30.0, BLADE + 85.0),
    ];
    model.plate(Stuff::Dark, &hole, 13.0);
    // Two rivets through grip and blade.
    for at in [
        Vec2::new(edge + 30.0, BLADE - 40.0),
        Vec2::new(edge + 90.0, BLADE - 40.0),
    ] {
        model.ball(Stuff::Metal, at.extend(0.0), Vec3::new(7.0, 7.0, 14.0));
    }
    model
}
