//! Glassblowing's tools: the Glass Pot (a thick fireclay crucible, widening
//! a little to its rolled lip, full of glowing glass; built standing), the
//! Blowing Iron (a long iron tube with a beech grip, a gather of hot glass
//! at its end), the Pontil (a thinner solid iron rod, a knob at its end and
//! a little glass at its tip) and the Jacks (two long steel blades sprung
//! from a bow, wooden grips at its shoulders).

use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

use crate::item_art::ranged::model::{Model, Stuff};

/// The Glass Pot's lip, and its radius there, in millimetres.
const LIP: f32 = 420.0;
const LIP_RADIUS: f32 = 230.0;

pub(super) fn glass_pot() -> Model {
    let mut model = Model::default();
    model.tube(
        Stuff::Second,
        &[
            (Vec3::ZERO, 170.0),
            (Vec3::new(0.0, 20.0, 0.0), 200.0),
            (Vec3::new(0.0, 220.0, 0.0), 220.0),
            (Vec3::new(0.0, LIP - 8.0, 0.0), LIP_RADIUS),
        ],
    );
    // The glass, just under the lip.
    model.tube(
        Stuff::Leather,
        &[
            (Vec3::new(0.0, LIP - 30.0, 0.0), LIP_RADIUS - 6.0),
            (Vec3::new(0.0, LIP - 20.0, 0.0), LIP_RADIUS - 6.0),
        ],
    );
    // The thick rolled lip, a ring round the mouth.
    let lip: Vec<(Vec3, f32)> = (0..=24)
        .map(|step| {
            let angle = step as f32 / 24.0 * TAU;
            let round = Vec3::new(angle.cos(), 0.0, angle.sin());
            (round * (LIP_RADIUS + 6.0) + Vec3::Y * LIP, 16.0)
        })
        .collect();
    model.tube(Stuff::Second, &lip);
    // Scorch marks low on its sides, where the fire licked it.
    for angle in [0.6f32, 2.2, 4.0] {
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        model.ball(
            Stuff::Dark,
            out * 205.0 + Vec3::Y * 90.0,
            Vec3::new(40.0, 50.0, 40.0),
        );
    }
    model
}

pub(super) fn blowing_iron() -> Model {
    let mut model = Model::default();
    // The mouthpiece's brass ring, the beech grip, then the long iron tube.
    model.rod(
        Stuff::Metal,
        &[(Vec2::new(0.0, 0.0), 12.0), (Vec2::new(0.0, 18.0), 12.0)],
    );
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(0.0, 18.0), 15.0),
            (Vec2::new(0.0, 200.0), 17.0),
            (Vec2::new(0.0, 380.0), 15.0),
        ],
    );
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(0.0, 380.0), 11.0),
            (Vec2::new(0.0, 1380.0), 10.0),
            (Vec2::new(0.0, 1420.0), 14.0),
        ],
    );
    // The gather of hot glass on its end, a little blown.
    model.ball(
        Stuff::Leather,
        Vec3::new(0.0, 1475.0, 0.0),
        Vec3::new(55.0, 65.0, 55.0),
    );
    model
}

pub(super) fn pontil() -> Model {
    let mut model = Model::default();
    // A knob at the held end, the solid rod, a little glass at its tip.
    model.ball(Stuff::Main, Vec3::ZERO, Vec3::new(16.0, 14.0, 16.0));
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(0.0, 0.0), 8.0),
            (Vec2::new(0.0, 1300.0), 7.0),
            (Vec2::new(0.0, 1320.0), 5.0),
        ],
    );
    model.ball(
        Stuff::Leather,
        Vec3::new(0.0, 1335.0, 0.0),
        Vec3::new(18.0, 22.0, 18.0),
    );
    model
}

/// How far apart the Jacks' blade tips are sprung, each side.
const TIP_GAP: f32 = 6.0;

pub(super) fn jacks() -> Model {
    let mut model = Model::default();
    // The bow at the top, a half circle the blades spring from.
    let bow: Vec<(Vec2, f32)> = (0..=8)
        .map(|step| {
            let angle = step as f32 / 8.0 * PI;
            (
                Vec2::new(angle.cos() * 22.0, 400.0 + angle.sin() * 30.0),
                5.0,
            )
        })
        .collect();
    model.rod(Stuff::Main, &bow);
    for side in [1.0f32, -1.0] {
        // A shoulder from the bow, a wooden grip on it, then the blade
        // narrowing to its tip, nearly meeting the other's.
        model.rod(
            Stuff::Main,
            &[
                (Vec2::new(side * 22.0, 400.0), 5.0),
                (Vec2::new(side * 24.0, 260.0), 5.0),
            ],
        );
        model.rod(
            Stuff::String,
            &[
                (Vec2::new(side * 22.5, 380.0), 9.0),
                (Vec2::new(side * 24.0, 290.0), 9.0),
            ],
        );
        model.slab(
            Stuff::Main,
            &[
                (Vec2::new(side * 24.0, 262.0), 4.0, 9.0),
                (Vec2::new(side * 16.0, 120.0), 3.0, 8.0),
                (Vec2::new(side * TIP_GAP, 0.0), 2.0, 5.0),
            ],
        );
    }
    model
}
