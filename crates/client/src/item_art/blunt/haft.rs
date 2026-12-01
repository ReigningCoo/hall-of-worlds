//! A blunt weapon's haft, handle or staff along y, with its fittings and
//! decoration.

use bevy::prelude::*;
use shared::blunt::{BluntForm, Decoration, Fitting, Taper};
use std::f32::consts::TAU;

use super::super::ranged::model::{Model, Stuff};
use super::shapes::{band, prism, sides};

/// The haft's half thickness at its widest, in millimetres.
pub(super) fn haft_radius(form: &BluntForm) -> f32 {
    (f32::from(form.thickness) / 2.0).max(4.0)
}

/// The haft from `bottom` up to `top` at `x`, in `stuff`, narrowing as its
/// taper says, with its fittings and decoration. `langets` reach down from the
/// top when it has them.
pub(super) fn haft(model: &mut Model, form: &BluntForm, stuff: Stuff, bottom: f32, top: f32) {
    let radius = haft_radius(form);
    let long = top - bottom;
    let at = |t: f32| bottom + long * t;
    let path: Vec<(f32, f32)> = match form.taper {
        Taper::None => vec![(bottom, radius), (top, radius)],
        Taper::ToEnds => vec![
            (bottom, radius * 0.75),
            (at(0.5), radius),
            (top, radius * 0.75),
        ],
        Taper::ToTip => vec![(bottom, radius), (top, radius * 0.6)],
    };
    prism(model, stuff, 0.0, &path, sides(form.section));
    fittings(model, form, bottom, top, radius);
    decoration(model, form, bottom, top, radius);
}

/// Each fitting it has, on a haft from `bottom` to `top`.
fn fittings(model: &mut Model, form: &BluntForm, bottom: f32, top: f32, radius: f32) {
    let long = top - bottom;
    let grip = bottom + long.min(450.0) * 0.45;
    for fitting in form.fittings.iter() {
        match fitting {
            Fitting::Langets => {
                let reach = (long * 0.3).min(300.0);
                for side in [-1.0, 1.0] {
                    let x = side * radius;
                    let strip = [
                        (Vec2::new(x, top - reach), 1.5, 4.0),
                        (Vec2::new(x, top), 1.5, 4.0),
                    ];
                    model.slab(Stuff::Metal, &strip);
                }
            }
            Fitting::Bands => {
                for t in [0.55, 0.75, 0.9] {
                    band(model, Stuff::Metal, bottom + long * t, radius * 1.12, 8.0);
                }
            }
            Fitting::Ferrule => {
                let cap = [(bottom - 2.0, radius * 1.08), (bottom + 30.0, radius * 1.1)];
                prism(model, Stuff::Metal, 0.0, &cap, 10);
            }
            Fitting::ButtSpike => {
                let from = Vec3::new(0.0, bottom, 0.0);
                model.cone(Stuff::Metal, from, from - Vec3::Y * 70.0, radius * 0.9);
            }
            Fitting::Rondel => {
                let y = bottom + long.min(600.0) * 0.55;
                let disc = [(y - 3.0, radius * 3.2), (y + 3.0, radius * 3.2)];
                prism(model, Stuff::Metal, 0.0, &disc, 12);
            }
            Fitting::Strap => {
                let at = Vec3::new(0.0, bottom - 25.0, 0.0);
                model.hoop(Stuff::Leather, at, 28.0, 2.5, 3.0);
            }
            Fitting::Grip => {
                let wrap = [(bottom + 10.0, radius * 1.1), (grip + 40.0, radius * 1.1)];
                prism(model, Stuff::Leather, 0.0, &wrap, 10);
                for at in 0..6 {
                    let y = bottom + 20.0 + (grip + 20.0 - bottom) * at as f32 / 6.0;
                    band(model, Stuff::Dark, y, radius * 1.16, 2.5);
                }
            }
            Fitting::Hook => {
                let from = Vec2::new(radius, grip + 60.0);
                let hook = [
                    (from, 2.0),
                    (from + Vec2::new(18.0, 10.0), 2.0),
                    (from + Vec2::new(20.0, 30.0), 2.0),
                ];
                model.rod(Stuff::Metal, &hook);
            }
            Fitting::Basket => basket(model, bottom + long.min(300.0) * 0.5, radius),
            Fitting::Keeper => {
                let tie = [(top - 40.0, radius * 1.05), (top + 10.0, radius * 0.7)];
                prism(model, Stuff::Leather, 0.0, &tie, 10);
            }
        }
    }
}

/// A singlestick's wicker basket: hoops round the hand, wider in the middle.
fn basket(model: &mut Model, y: f32, radius: f32) {
    for (t, wide) in [(-0.5f32, 0.6f32), (0.0, 1.0), (0.5, 0.75)] {
        let centre = Vec3::new(0.0, y + 55.0 + t * 60.0, 0.0);
        let ring: Vec<(Vec3, f32)> = (0..=12)
            .map(|step| {
                let angle = step as f32 / 12.0 * TAU;
                let round = Vec3::new(angle.cos(), 0.0, angle.sin()) * (radius + 45.0 * wide);
                (centre + round, 2.5)
            })
            .collect();
        model.tube(Stuff::Light, &ring);
    }
}

/// Carving, tacks, inlay and tassels; blackening is its colour.
fn decoration(model: &mut Model, form: &BluntForm, bottom: f32, top: f32, radius: f32) {
    let long = top - bottom;
    match form.decoration {
        Decoration::Carved | Decoration::Engraved => {
            for at in 1..6 {
                band(
                    model,
                    Stuff::Dark,
                    bottom + long * at as f32 / 6.0,
                    radius * 1.04,
                    3.0,
                );
            }
        }
        Decoration::Inlaid => {
            for at in [0.3, 0.6] {
                band(model, Stuff::Light, bottom + long * at, radius * 1.04, 6.0);
            }
        }
        Decoration::Tacks => {
            for at in 0..8 {
                let y = bottom + long * (0.35 + at as f32 * 0.07);
                let side = if at % 2 == 0 { 1.0 } else { -1.0 };
                let place = Vec3::new(side * radius * 0.5, y, radius * 0.85);
                model.ball(Stuff::Metal, place, Vec3::splat(2.5));
            }
        }
        Decoration::Tasselled => {
            let knot = Vec3::new(0.0, bottom - 10.0, 0.0);
            model.ball(Stuff::String, knot, Vec3::splat(7.0));
            for at in 0..5 {
                let x = (at as f32 - 2.0) * 3.0;
                model.bar(Stuff::String, knot, knot + Vec3::new(x, -55.0, 0.0), 1.8);
            }
        }
        Decoration::Plain | Decoration::Blackened => {}
    }
}
