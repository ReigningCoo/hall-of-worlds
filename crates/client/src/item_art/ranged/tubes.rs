//! Blowguns and spear-throwers, standing end up.

use bevy::prelude::*;
use shared::ranged::{Design, RangedForm};

use super::model::{Model, Stuff};

/// A blowgun: a long tube (the main part) with a mouthpiece (the second) at
/// the bottom and bands along it; a sumpitan with a spear blade bound on top.
pub(super) fn blowgun(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let long = f32::from(form.length);
    let (top, bottom) = (long / 2.0, -long / 2.0);
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(0.0, bottom + 60.0), 14.0),
            (Vec2::new(0.0, top), 11.0),
        ],
    );
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(0.0, bottom), 18.0),
            (Vec2::new(0.0, bottom + 70.0), 15.0),
        ],
    );
    for share in [0.3, 0.55, 0.8] {
        let at = bottom + long * share;
        model.rod(
            Stuff::String,
            &[
                (Vec2::new(0.0, at - 12.0), 15.0),
                (Vec2::new(0.0, at + 12.0), 15.0),
            ],
        );
    }
    if form.design == Design::Sumpitan {
        let base = Vec2::new(14.0, top - 220.0);
        model.plate(
            Stuff::Metal,
            &[
                base,
                base + Vec2::new(16.0, 60.0),
                Vec2::new(14.0, top + 140.0),
                base + Vec2::new(-6.0, 60.0),
            ],
            2.0,
        );
        model.rod(
            Stuff::String,
            &[
                (base + Vec2::new(0.0, 10.0), 16.0),
                (base + Vec2::new(0.0, 60.0), 16.0),
            ],
        );
    }
    model
}

/// A spear-thrower: a shaft or board with a spur at the top for the dart's
/// butt and a grip at the bottom; an atlatl with its finger loops and a stone
/// weight, a woomera a broad hollowed leaf.
pub(super) fn spear_thrower(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let long = f32::from(form.length);
    let (top, bottom) = (long / 2.0, -long / 2.0);
    match form.design {
        Design::Woomera => model.slab(
            Stuff::Main,
            &[
                (Vec2::new(0.0, bottom), 14.0, 12.0),
                (Vec2::new(0.0, bottom + long * 0.25), 40.0, 8.0),
                (Vec2::new(0.0, bottom + long * 0.6), 55.0, 7.0),
                (Vec2::new(0.0, top - 30.0), 18.0, 8.0),
            ],
        ),
        _ => model.slab(
            Stuff::Main,
            &[
                (Vec2::new(0.0, bottom), 16.0, 9.0),
                (Vec2::new(0.0, top - 20.0), 12.0, 7.0),
            ],
        ),
    }
    // The spur: a peg sticking forward at the top.
    model.cone(
        Stuff::Second,
        Vec3::new(0.0, top - 30.0, 8.0),
        Vec3::new(0.0, top, 40.0),
        9.0,
    );
    let grip = bottom + 50.0;
    match form.design {
        Design::Atlatl => {
            for side in [-1.0, 1.0] {
                model.hoop(
                    Stuff::Leather,
                    Vec3::new(side * 24.0, grip + 30.0, 0.0),
                    16.0,
                    3.0,
                    3.0,
                );
            }
            model.block(
                Stuff::Light,
                Vec3::new(0.0, bottom + long * 0.4, 0.0),
                Vec3::new(30.0, 22.0, 12.0),
            );
        }
        Design::Woomera => model.ball(
            Stuff::Dark,
            Vec3::new(0.0, bottom + 10.0, 0.0),
            Vec3::new(22.0, 26.0, 18.0),
        ),
        _ => model.rod(
            Stuff::Leather,
            &[
                (Vec2::new(0.0, bottom), 19.0),
                (Vec2::new(0.0, grip + 40.0), 19.0),
            ],
        ),
    }
    model
}
