//! Heads on top of a haft (maces, the goedendag, the aklys) and what may
//! stand on top of any head.

use bevy::prelude::*;
use shared::blunt::{BluntForm, Head, Top};
use std::f32::consts::TAU;

use super::super::ranged::model::{Model, Stuff};
use super::shapes::{merge, prism, radius_of, spikes, studs};

/// A head on the haft's top at `base`, `form.head` long: what it is by its
/// kind, with spikes if it has them. Returns the head's top.
pub(super) fn top_head(model: &mut Model, form: &BluntForm, base: f32) -> f32 {
    let long = f32::from(form.head).max(30.0);
    // A little larger than life, or a head is lost on a long haft in its picture.
    let radius = (radius_of(form.girth) * 1.3).max(long * 0.25);
    let middle = base + long / 2.0;
    let centre = Vec3::new(0.0, middle, 0.0);
    match form.head_kind {
        Head::Flanged => flanges(model, form, base, long, radius),
        Head::Disc => {
            // Stacked discs, as a ribbed head.
            for at in 0..4 {
                let y = base + long * (at as f32 + 0.5) / 4.0;
                let disc = [(y - long * 0.08, radius), (y + long * 0.08, radius)];
                prism(model, Stuff::Main, 0.0, &disc, 12);
            }
            let core = [(base, radius * 0.5), (base + long, radius * 0.5)];
            prism(model, Stuff::Main, 0.0, &core, 10);
        }
        Head::Pear => {
            let pear = [
                (base, radius * 0.35),
                (base + long * 0.35, radius),
                (base + long * 0.7, radius * 0.85),
                (base + long, radius * 0.3),
            ];
            prism(model, Stuff::Main, 0.0, &pear, 12);
        }
        Head::SpikedBall => {
            let scale = Vec3::new(radius, long / 2.0, radius);
            model.ball(Stuff::Main, centre, scale);
            spikes(
                model,
                Stuff::Metal,
                centre,
                radius.min(long / 2.0),
                radius * 0.55,
            );
        }
        Head::Studded => {
            let body = [(base, radius * 0.8), (base + long, radius)];
            prism(model, Stuff::Main, 0.0, &body, 8);
            studs(model, Stuff::Metal, base, base + long, radius);
        }
        Head::Thickened => {
            let body = [(base, radius * 0.7), (base + long, radius)];
            prism(model, Stuff::Main, 0.0, &body, 10);
            let cap = [
                (base + long - 15.0, radius * 1.08),
                (base + long, radius * 1.08),
            ];
            prism(model, Stuff::Metal, 0.0, &cap, 10);
        }
        _ => {
            let scale = Vec3::new(radius, long / 2.0, radius);
            model.ball(Stuff::Main, centre, scale);
        }
    }
    if form.spikes && !matches!(form.head_kind, Head::SpikedBall | Head::Studded) {
        spikes(model, Stuff::Metal, centre, radius * 0.9, radius * 0.4);
    }
    top_spike(model, form.top, base + long, radius)
}

/// A flanged head: plates standing out round the haft, wider in the middle,
/// on a collar.
fn flanges(model: &mut Model, form: &BluntForm, base: f32, long: f32, radius: f32) {
    let collar = [(base, radius * 0.35), (base + long, radius * 0.35)];
    prism(model, Stuff::Main, 0.0, &collar, 10);
    let count = form.flanges.clamp(3, 12);
    let outline = [
        Vec2::new(radius * 0.2, base),
        Vec2::new(radius * 0.9, base + long * 0.25),
        Vec2::new(radius, base + long * 0.55),
        Vec2::new(radius * 0.7, base + long * 0.9),
        Vec2::new(radius * 0.2, base + long),
    ];
    for at in 0..count {
        let mut flange = Model::default();
        flange.plate(Stuff::Main, &outline, 2.5);
        let angle = at as f32 / f32::from(count) * TAU + 0.3;
        merge(model, flange, Quat::from_rotation_y(angle), Vec3::ZERO);
    }
}

/// A spike on the very top, from `y`; returns the top.
pub(super) fn top_spike(model: &mut Model, top: Top, y: f32, radius: f32) -> f32 {
    let long = match top {
        Top::None => return y,
        Top::ShortSpike => 60.0,
        Top::LongSpike => 160.0,
    };
    let from = Vec3::new(0.0, y - 5.0, 0.0);
    let tip = Vec3::new(0.0, y + long, 0.0);
    model.cone(Stuff::Metal, from, tip, (radius * 0.35).clamp(5.0, 12.0));
    y + long
}
