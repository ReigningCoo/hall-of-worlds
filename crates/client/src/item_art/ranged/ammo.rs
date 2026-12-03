//! Ammunition standing point up: arrows and bolts by their heads, darts, sling
//! shot and pellets. A broken shaft keeps its head and ends in splinters; a
//! deformed bullet is squashed flat.

use bevy::prelude::*;
use shared::ranged::{Ammo, AmmoMake, Head};

use super::model::{Model, Stuff};
use super::thrown::flights;

/// How long one is whole, its shaft's radius and its head's length, in
/// millimetres.
fn sizes(ammo: Ammo) -> (f32, f32, f32) {
    match ammo {
        Ammo::Arrow => (760.0, 4.5, 60.0),
        Ammo::Bolt => (360.0, 6.5, 50.0),
        Ammo::BlowgunDart => (250.0, 3.0, 24.0),
        _ => (1500.0, 7.0, 90.0),
    }
}

/// A piece of ammunition, the shaft in the main stuff and stone in the second.
pub(super) fn ammo(make: AmmoMake) -> Model {
    let mut model = Model::default();
    match make.ammo {
        Ammo::SlingStone => model.ball(Stuff::Second, Vec3::ZERO, Vec3::new(24.0, 18.0, 16.0)),
        Ammo::ClayShot => model.ball(Stuff::Second, Vec3::ZERO, Vec3::splat(19.0)),
        Ammo::ClayPellet => model.ball(Stuff::Second, Vec3::ZERO, Vec3::splat(6.0)),
        Ammo::LeadBullet if make.damaged => {
            model.ball(Stuff::Main, Vec3::ZERO, Vec3::new(13.0, 9.0, 5.0));
        }
        Ammo::LeadBullet => {
            // A glans: an almond, pointed at both ends.
            model.tube(
                Stuff::Main,
                &[
                    (Vec3::new(0.0, -18.0, 0.0), 0.5),
                    (Vec3::new(0.0, -8.0, 0.0), 7.0),
                    (Vec3::new(0.0, 8.0, 0.0), 7.0),
                    (Vec3::new(0.0, 18.0, 0.0), 0.5),
                ],
            );
        }
        shafted => shaft(&mut model, shafted, make),
    }
    model
}

/// An arrow, bolt or dart: shaft, head, flights, broken if it is.
fn shaft(model: &mut Model, ammo: Ammo, make: AmmoMake) {
    let (long, radius, head) = sizes(ammo);
    let top = long / 2.0;
    let bottom = if make.damaged { top - long * 0.6 } else { -top };
    let point = top - head;
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(0.0, bottom), radius),
            (Vec2::new(0.0, point), radius),
        ],
    );
    match (ammo, make.head) {
        (Ammo::BlowgunDart, _) => {
            model.cone(
                Stuff::Main,
                Vec3::new(0.0, point, 0.0),
                Vec3::new(0.0, top, 0.0),
                radius,
            );
            if !make.damaged {
                // The wad of kapok that seals the tube.
                model.cone(
                    Stuff::Light,
                    Vec3::new(0.0, bottom + 35.0, 0.0),
                    Vec3::new(0.0, bottom, 0.0),
                    8.0,
                );
            }
        }
        (Ammo::SpearThrowerDart, _) => model.plate(
            Stuff::Second,
            &[
                Vec2::new(-radius * 2.2, point),
                Vec2::new(radius * 2.2, point + head * 0.2),
                Vec2::new(0.0, top),
            ],
            3.0,
        ),
        (_, head_kind) => add_head(model, head_kind.unwrap_or(Head::Bodkin), point, top, radius),
    }
    if make.damaged {
        splinters(model, bottom, radius);
    } else {
        let feathers = if make.head == Some(Head::FluFlu) {
            3.0
        } else {
            2.0
        };
        let length = if ammo == Ammo::Bolt { 0.22 } else { 0.18 };
        flights(model, bottom + 15.0, long * length, radius * feathers + 6.0);
        model.rod(
            Stuff::Light,
            &[
                (Vec2::new(0.0, bottom - 6.0), radius * 1.1),
                (Vec2::new(0.0, bottom + 10.0), radius * 1.1),
            ],
        );
    }
}

/// An arrow's or bolt's head, from its base up to its tip.
pub(in crate::item_art) fn add_head(
    model: &mut Model,
    head: Head,
    base: f32,
    top: f32,
    radius: f32,
) {
    let at = |x: f32, y: f32| Vec2::new(x, y);
    let length = top - base;
    let socket = |model: &mut Model| {
        model.rod(
            Stuff::Metal,
            &[
                (at(0.0, base - 8.0), radius * 1.3),
                (at(0.0, base + length * 0.3), radius * 1.3),
            ],
        );
    };
    match head {
        Head::Bodkin => {
            socket(model);
            model.cone(
                Stuff::Metal,
                Vec3::new(0.0, base, 0.0),
                Vec3::new(0.0, top, 0.0),
                radius * 1.5,
            );
        }
        Head::Broadhead | Head::Barbed => {
            socket(model);
            let wide = radius * if head == Head::Barbed { 4.5 } else { 5.0 };
            let back = if head == Head::Barbed {
                base - length * 0.25
            } else {
                base
            };
            model.plate(
                Stuff::Metal,
                &[
                    at(0.0, base + length * 0.15),
                    at(wide, back),
                    at(0.0, top),
                    at(-wide, back),
                ],
                1.2,
            );
        }
        Head::Trilobate => {
            socket(model);
            for turn in [0.0f32, 2.1, 4.2] {
                let out = Vec3::new(turn.cos(), 0.0, turn.sin()) * radius * 2.6;
                let middle = Vec3::new(0.0, base, 0.0);
                model.face(
                    Stuff::Metal,
                    [middle, middle + out, Vec3::new(0.0, top, 0.0)],
                    out,
                );
                model.face(
                    Stuff::Metal,
                    [middle, Vec3::new(0.0, top, 0.0), middle + out],
                    -out,
                );
            }
        }
        Head::Blunt => model.rod(
            Stuff::Dark,
            &[
                (at(0.0, base), radius * 2.4),
                (at(0.0, top - length * 0.5), radius * 2.6),
            ],
        ),
        Head::Fire => {
            socket(model);
            model.cone(
                Stuff::Metal,
                Vec3::new(0.0, base + length * 0.4, 0.0),
                Vec3::new(0.0, top, 0.0),
                radius * 1.6,
            );
            model.ball(
                Stuff::Dark,
                Vec3::new(0.0, base, 0.0),
                Vec3::new(radius * 3.0, length * 0.35, radius * 3.0),
            );
        }
        Head::Whistling | Head::FluFlu => {
            model.cone(
                Stuff::Metal,
                Vec3::new(0.0, base + length * 0.5, 0.0),
                Vec3::new(0.0, top, 0.0),
                radius * 1.4,
            );
            if head == Head::Whistling {
                model.ball(
                    Stuff::Light,
                    Vec3::new(0.0, base + length * 0.2, 0.0),
                    Vec3::new(radius * 3.2, length * 0.32, radius * 3.2),
                );
            }
        }
    }
}

/// A snapped end: a few splinters of the shaft standing out.
fn splinters(model: &mut Model, at: f32, radius: f32) {
    for (x, reach) in [(-0.6, 22.0), (0.1, 34.0), (0.6, 16.0)] {
        model.cone(
            Stuff::Main,
            Vec3::new(x * radius, at + 4.0, 0.0),
            Vec3::new(x * radius * 1.8, at - reach, 0.0),
            radius * 0.55,
        );
    }
}
