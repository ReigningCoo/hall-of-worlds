//! Slings, darts, stars and throwing irons, standing point up.

use bevy::prelude::*;
use shared::ranged::{Design, RangedForm};

use super::model::{Model, Stuff};

/// A sling laid flat: its pouch at the bottom, the two cords up from it, one
/// ending in a finger loop. A staff sling is a staff with a short sling at its top.
pub(super) fn sling(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let long = f32::from(form.length);
    if form.design == Design::StaffSling {
        let top = long / 2.0;
        model.rod(
            Stuff::Main,
            &[(Vec2::new(0.0, -top), 16.0), (Vec2::new(0.0, top), 13.0)],
        );
        let pouch = Vec2::new(40.0, top - 420.0);
        model.rod(
            Stuff::String,
            &[
                (Vec2::new(8.0, top - 20.0), 3.0),
                (pouch + Vec2::Y * 30.0, 3.0),
            ],
        );
        model.ball(
            Stuff::Second,
            pouch.extend(0.0),
            Vec3::new(30.0, 45.0, 12.0),
        );
        return model;
    }
    // A plain sling is about a metre of cord; it is shown folded in half.
    let half = long / 4.0;
    let pouch = Vec2::new(0.0, -half);
    model.plate(
        Stuff::Second,
        &[
            pouch + Vec2::new(0.0, -55.0),
            pouch + Vec2::new(38.0, 0.0),
            pouch + Vec2::new(0.0, 55.0),
            pouch + Vec2::new(-38.0, 0.0),
        ],
        4.0,
    );
    for side in [-1.0, 1.0] {
        model.rod(
            Stuff::Main,
            &[
                (pouch + Vec2::new(side * 30.0, 10.0), 3.5),
                (Vec2::new(side * 30.0, half * 0.2), 3.5),
                (Vec2::new(side * 12.0, half), 3.5),
            ],
        );
    }
    model.hoop(
        Stuff::Main,
        Vec3::new(-12.0, half + 22.0, 0.0),
        20.0,
        3.5,
        3.5,
    );
    model
}

/// A dart: a head on a shaft with flights at its tail; a plumbata with its lead
/// weight behind the head.
pub(super) fn dart(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let long = f32::from(form.length);
    match form.design {
        Design::ThrowingStar => return star(6, 8.0),
        Design::Shuriken => return star(4, 3.0),
        Design::Chakram => return chakram(long),
        Design::ThrowingIron => return throwing_iron(long),
        _ => {}
    }
    let (top, bottom) = (long / 2.0, -long / 2.0);
    let head = long * 0.22;
    let radius = 6.0 + long / 200.0;
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(0.0, bottom), radius),
            (Vec2::new(0.0, top - head), radius),
        ],
    );
    let base = Vec2::new(0.0, top - head);
    model.plate(
        Stuff::Main,
        &[
            base + Vec2::new(-radius * 1.6, 0.0),
            base + Vec2::new(radius * 1.6, 0.0),
            Vec2::new(0.0, top),
        ],
        2.5,
    );
    model.rod(
        Stuff::Main,
        &[
            (base - Vec2::Y * head * 0.3, radius * 1.15),
            (base, radius * 1.15),
        ],
    );
    if form.design == Design::Plumbata {
        model.ball(
            Stuff::Dark,
            (base - Vec2::Y * head * 0.6).extend(0.0),
            Vec3::splat(radius * 2.2),
        );
    }
    flights(&mut model, bottom, long * 0.18, radius * 3.0);
    model
}

/// Three vanes at a shaft's tail, from `bottom` up `length`, standing out
/// `out`: one each side in the picture's plane, one towards the camera.
pub(super) fn flights(model: &mut Model, bottom: f32, length: f32, out: f32) {
    for side in [-1.0f32, 1.0] {
        model.plate(
            Stuff::Feather,
            &[
                Vec2::new(0.0, bottom + length * 0.1),
                Vec2::new(0.0, bottom + length),
                Vec2::new(side * out, bottom + length * 0.15),
                Vec2::new(side * out, bottom),
            ],
            0.8,
        );
    }
    let front: Vec<(Vec3, f32)> = (0..=4)
        .map(|step| {
            let t = step as f32 / 4.0;
            (
                Vec3::new(0.0, bottom + length * t, out * 0.5 * (1.0 - t * 0.7)),
                1.0 + out * 0.3 * (1.0 - t),
            )
        })
        .collect();
    model.tube(Stuff::Feather, &front);
}

/// A flat star of `points` points round a hole.
fn star(points: usize, hole: f32) -> Model {
    let mut model = Model::default();
    let outline: Vec<Vec2> = (0..points * 2)
        .map(|at| {
            let angle = at as f32 / (points * 2) as f32 * std::f32::consts::TAU;
            let reach = if at % 2 == 0 { 50.0 } else { 15.0 };
            Vec2::from_angle(angle + std::f32::consts::FRAC_PI_2) * reach
        })
        .collect();
    model.plate(Stuff::Main, &outline, 1.5);
    model.hoop(Stuff::Dark, Vec3::Z * 1.6, hole, 1.0, 0.3);
    model
}

/// A flat ring with a sharp outer edge.
fn chakram(across: f32) -> Model {
    let mut model = Model::default();
    let radius = across / 2.0;
    model.hoop(Stuff::Main, Vec3::ZERO, radius * 0.88, radius * 0.1, 2.0);
    model
}

/// A throwing iron: a handle and a shaft with blades out to the sides.
fn throwing_iron(long: f32) -> Model {
    let mut model = Model::default();
    let (top, bottom) = (long / 2.0, -long / 2.0);
    model.rod(
        Stuff::Leather,
        &[
            (Vec2::new(0.0, bottom), 12.0),
            (Vec2::new(0.0, bottom + long * 0.25), 12.0),
        ],
    );
    model.slab(
        Stuff::Main,
        &[
            (Vec2::new(0.0, bottom + long * 0.25), 7.0, 3.0),
            (Vec2::new(0.0, top - long * 0.2), 7.0, 3.0),
            (Vec2::new(long * 0.12, top), 2.0, 3.0),
        ],
    );
    for (along, side, reach) in [(0.45, 1.0, 0.3), (0.6, -1.0, 0.34), (0.3, -1.0, 0.18)] {
        let from = Vec2::new(0.0, bottom + long * along);
        let to = from + Vec2::new(side * long * reach, long * reach * 0.4);
        model.plate(
            Stuff::Main,
            &[from - Vec2::Y * 18.0, to, from + Vec2::Y * 18.0],
            2.5,
        );
    }
    model
}
