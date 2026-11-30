//! Throwing clubs standing head up, and the boomerang lying in its L.

use bevy::prelude::*;
use shared::ranged::{Design, RangedForm};

use super::model::{Model, Stuff};

/// Points along a curved stick.
const STEPS: usize = 12;

/// A throwing club by design: a flat curved stick, a club swelling to its end,
/// a knobkerrie's or rungu's ball on a shaft, a waddy's paddle, a valari's
/// crescent.
pub(super) fn club(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let long = f32::from(form.length);
    let (top, bottom) = (long / 2.0, -long / 2.0);
    let along = |t: f32| bottom + long * t;
    match form.design {
        Design::Kylie | Design::ThrowingStick | Design::Valari => {
            let bend = match form.design {
                Design::Valari => 0.3,
                Design::Kylie => 0.18,
                _ => 0.08,
            };
            let path: Vec<(Vec2, f32, f32)> = (0..=STEPS)
                .map(|step| {
                    let t = step as f32 / STEPS as f32;
                    let x = bend * long * (1.0 - (2.0 * t - 1.0).powi(2));
                    let wide = if form.design == Design::Valari {
                        8.0 + 22.0 * t
                    } else {
                        22.0
                    };
                    (Vec2::new(x, along(t)), 6.0, wide)
                })
                .collect();
            model.slab(Stuff::Main, &path);
            if form.design == Design::Valari {
                model.ball(Stuff::Main, Vec3::new(0.0, bottom, 0.0), Vec3::splat(16.0));
            }
        }
        Design::Knobkerrie | Design::Rungu => {
            let knob = if form.design == Design::Rungu {
                45.0
            } else {
                38.0
            };
            model.rod(
                Stuff::Main,
                &[
                    (Vec2::new(0.0, bottom), 14.0),
                    (Vec2::new(0.0, top - knob), 12.0),
                ],
            );
            let squash = if form.design == Design::Rungu {
                1.25
            } else {
                1.0
            };
            model.ball(
                Stuff::Main,
                Vec3::new(0.0, top - knob, 0.0),
                Vec3::new(knob, knob * squash, knob),
            );
        }
        Design::Waddy => model.slab(
            Stuff::Main,
            &[
                (Vec2::new(0.0, bottom), 13.0, 13.0),
                (Vec2::new(0.0, along(0.4)), 14.0, 14.0),
                (Vec2::new(0.0, along(0.85)), 34.0, 16.0),
                (Vec2::new(0.0, top), 12.0, 10.0),
            ],
        ),
        _ => model.rod(
            Stuff::Main,
            &[
                (Vec2::new(0.0, bottom), 14.0),
                (Vec2::new(0.0, along(0.5)), 17.0),
                (Vec2::new(0.0, along(0.85)), 30.0),
                (Vec2::new(0.0, top), 18.0),
            ],
        ),
    }
    model
}

/// A boomerang lying flat in its picture's L: its elbow at the bottom left, an
/// arm up and an arm along, flat and rounded at the ends.
pub(super) fn boomerang(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let reach = f32::from(form.length) / 2.0;
    // A smooth curve from the top of the upright arm, past the elbow, to the
    // end of the other.
    let [from, corner, to] = [
        Vec2::new(-0.75, 0.95),
        Vec2::new(-0.95, -0.95),
        Vec2::new(0.95, -0.75),
    ]
    .map(|at| at * reach);
    let path: Vec<(Vec2, f32, f32)> = (0..=STEPS * 2)
        .map(|step| {
            let t = step as f32 / (STEPS * 2) as f32;
            let at = from * (1.0 - t) * (1.0 - t) + corner * 2.0 * (1.0 - t) * t + to * t * t;
            let arm = if (0.08..0.92).contains(&t) {
                26.0
            } else {
                18.0
            };
            (at, arm, 5.0)
        })
        .collect();
    model.slab(Stuff::Main, &path);
    model
}
