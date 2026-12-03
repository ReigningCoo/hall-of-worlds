//! Buckles, rivets, cask hoops and fittings, in millimetres: x across, y up,
//! z out of the picture.

use bevy::prelude::*;
use shared::part::{BuckleShape, Fitting};

use crate::item_art::ranged::model::{Model, Stuff};

const METAL: Stuff = Stuff::Main;

fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A closed loop of rod through `corners`.
fn frame(model: &mut Model, corners: &[Vec2], radius: f32) {
    let mut path: Vec<(Vec2, f32)> = corners.iter().map(|&corner| (corner, radius)).collect();
    path.push((corners[0], radius));
    model.rod(METAL, &path);
}

/// A buckle by its shape, its pin across from the left.
pub(super) fn buckle(model: &mut Model, shape: BuckleShape) {
    let square = [
        at(-30.0, -25.0),
        at(30.0, -25.0),
        at(30.0, 25.0),
        at(-30.0, 25.0),
    ];
    match shape {
        BuckleShape::Frame | BuckleShape::Plate | BuckleShape::Roller => {
            frame(model, &square, 4.0);
        }
        BuckleShape::DRing => {
            let mut d = vec![at(-30.0, 25.0), at(-30.0, -25.0)];
            d.extend((0..=8).map(|step| {
                let angle = -std::f32::consts::FRAC_PI_2 + step as f32 / 8.0 * std::f32::consts::PI;
                at(-5.0 + angle.cos() * 35.0, angle.sin() * 25.0)
            }));
            frame(model, &d, 4.0);
        }
        BuckleShape::Double => {
            frame(
                model,
                &[
                    at(-45.0, -25.0),
                    at(45.0, -25.0),
                    at(45.0, 25.0),
                    at(-45.0, 25.0),
                ],
                4.0,
            );
            model.rod(METAL, &[(at(0.0, -25.0), 3.5), (at(0.0, 25.0), 3.5)]);
        }
    }
    let pin_from = if shape == BuckleShape::Double {
        0.0
    } else {
        -30.0
    };
    model.rod(METAL, &[(at(pin_from, 0.0), 2.5), (at(36.0, 2.0), 2.0)]);
    match shape {
        BuckleShape::Roller => model.rod(METAL, &[(at(30.0, -20.0), 7.0), (at(30.0, 20.0), 7.0)]),
        BuckleShape::Plate => {
            let plate = [
                at(-75.0, -22.0),
                at(-34.0, -22.0),
                at(-34.0, 22.0),
                at(-75.0, 22.0),
            ];
            model.plate(METAL, &plate, 2.0);
        }
        _ => {}
    }
}

/// A few rivets lying about: domed heads on their shanks.
pub(super) fn rivets(model: &mut Model) {
    for (x, y) in [(-20.0, 14.0), (14.0, 18.0), (-6.0, -14.0), (24.0, -12.0)] {
        model.ball(METAL, Vec3::new(x, y + 4.0, 0.0), Vec3::new(6.0, 4.0, 6.0));
        model.bar(
            METAL,
            Vec3::new(x, y + 4.0, 0.0),
            Vec3::new(x, y - 8.0, 0.0),
            2.5,
        );
    }
}

/// A cask's hoops, nested.
pub(super) fn hoops(model: &mut Model) {
    for (n, radius) in [260.0, 300.0, 340.0].into_iter().enumerate() {
        let centre = Vec3::new(0.0, n as f32 * 12.0, n as f32 * -6.0);
        model.hoop(METAL, centre, radius, 6.0, 22.0);
    }
}

/// A set of fittings.
pub(super) fn fittings(model: &mut Model, fitting: Fitting) {
    match fitting {
        Fitting::Ferrule => model.rod(METAL, &[(at(0.0, -22.0), 17.0), (at(0.0, 22.0), 17.0)]),
        Fitting::ButtSpike => {
            model.rod(METAL, &[(at(0.0, 0.0), 15.0), (at(0.0, 50.0), 15.0)]);
            model.cone(METAL, Vec3::ZERO, Vec3::new(0.0, -70.0, 0.0), 15.0);
        }
        Fitting::Langets => {
            for x in [-12.0, 12.0] {
                model.slab(
                    METAL,
                    &[(at(x, -150.0), 2.0, 8.0), (at(x, 150.0), 2.0, 8.0)],
                );
            }
        }
        Fitting::CrossbowLock => {
            model.hoop(METAL, Vec3::new(0.0, 30.0, 0.0), 14.0, 8.0, 10.0);
            model.rod(
                METAL,
                &[
                    (at(0.0, 14.0), 4.0),
                    (at(8.0, -60.0), 4.0),
                    (at(30.0, -90.0), 3.0),
                ],
            );
        }
        Fitting::Hinges => {
            for side in [-1.0, 1.0] {
                let leaf = [
                    at(side * 4.0, -40.0),
                    at(side * 70.0, -25.0),
                    at(side * 70.0, 25.0),
                    at(side * 4.0, 40.0),
                ];
                model.plate(METAL, &leaf, 1.5);
            }
            model.rod(METAL, &[(at(0.0, -42.0), 5.0), (at(0.0, 42.0), 5.0)]);
        }
        Fitting::CornerPlates => {
            // Two Ls, each two strips (plates are fanned from their middle).
            for (x, y) in [(-50.0, 30.0), (50.0, -30.0)] {
                let foot = [
                    at(x - 30.0, y - 30.0),
                    at(x + 30.0, y - 30.0),
                    at(x + 30.0, y - 15.0),
                    at(x - 30.0, y - 15.0),
                ];
                let side = [
                    at(x - 30.0, y - 15.0),
                    at(x - 15.0, y - 15.0),
                    at(x - 15.0, y + 30.0),
                    at(x - 30.0, y + 30.0),
                ];
                model.plate(METAL, &foot, 1.5);
                model.plate(METAL, &side, 1.5);
            }
        }
        Fitting::ShieldBoss => {
            // A dome on a round flange.
            model.ball(
                METAL,
                Vec3::new(0.0, 0.0, 10.0),
                Vec3::new(55.0, 55.0, 40.0),
            );
            model.hoop(METAL, Vec3::ZERO, 70.0, 14.0, 3.0);
        }
        Fitting::ShieldRim => {
            // A strip coiled ready to bend round a shield.
            for (n, radius) in [80.0, 92.0].into_iter().enumerate() {
                model.hoop(
                    METAL,
                    Vec3::new(0.0, n as f32 * 6.0, 0.0),
                    radius,
                    4.0,
                    12.0,
                );
            }
        }
    }
}
