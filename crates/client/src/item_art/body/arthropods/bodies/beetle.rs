//! A beetle: a small head under the edge of a broad shield, and two hard wing cases
//! meeting in a line down the middle of its back, over a belly in plates.

use bevy::prelude::*;
use shared::body::{Horns, Layout};

use super::super::grid::grid;
use super::super::plates::{Fine, Outline, on_curve, tube};
use super::super::{Kind, Made, Paint, Sizes, feelers, jaws};

/// Its shield, narrow at the front, widest near its back.
const SHIELD: [[f32; 5]; 6] = [
    [0.4, 0.84, 0.86, 0.5, 0.0],
    [0.46, 1.08, 1.12, 0.62, 0.0],
    [0.6, 1.14, 1.2, 0.66, 0.0],
    [0.82, 0.98, 0.94, 0.62, -0.02],
    [0.97, 0.72, 0.66, 0.5, -0.06],
    [1.02, 0.46, 0.36, 0.34, -0.08],
];
/// Its underside, from its tail's end to its shield, and in what shares of its length.
const BELLY: [[f32; 5]; 6] = [
    [-0.96, 0.12, 0.1, 0.1, -0.3],
    [-0.88, 0.6, 0.4, 0.42, -0.24],
    [-0.5, 1.08, 0.6, 0.72, -0.14],
    [-0.1, 1.1, 0.6, 0.78, -0.08],
    [0.2, 1.0, 0.6, 0.76, -0.06],
    [0.4, 0.5, 0.4, 0.5, -0.06],
];
const PLATES: [f32; 6] = [-0.96, -0.74, -0.54, -0.34, -0.1, 0.4];
const HEAD: [[f32; 5]; 5] = [
    [-1.3, 0.6, 0.6, 0.55, 0.0],
    [-0.5, 0.86, 0.72, 0.66, -0.02],
    [0.2, 0.84, 0.62, 0.6, -0.08],
    [0.7, 0.62, 0.38, 0.42, -0.18],
    [0.96, 0.34, 0.14, 0.2, -0.26],
];
/// How many grooves run down a wing case.
const GROOVES: usize = 4;

pub(super) fn build(layout: &Layout, sizes: &Sizes) -> Made {
    let mut made = Made::default();
    let body = Vec3::new(sizes.across, sizes.deep, sizes.front);
    let shield = Outline::new(&SHIELD, sizes.base, body);
    made.trunk.add_shaped(shield.whole(Fine(9, 18)));
    // Its belly goes on under its shield, along its abdomen's length and its own.
    let rear = if sizes.rear > 0.0 {
        sizes.rear
    } else {
        sizes.front * 0.4
    };
    let belly = Outline::new(
        &BELLY,
        sizes.base,
        Vec3::new(sizes.across, sizes.deep, rear),
    );
    made.trunk.add_shaped(belly.plates(&PLATES, Fine(3, 12)));
    if sizes.rear > 0.0 {
        cases(&mut made, layout, sizes);
    }
    if let Some((middle, half)) = sizes.head {
        head(&mut made, layout, middle, half);
    }
    made
}

/// A wing case's surface: along it from its tail end (`x`), round it from its lower edge
/// to the middle of the back (`y`).
fn case(layout: &Layout, sizes: &Sizes) -> impl Fn(Vec2) -> Vec3 {
    let rise = layout.parts.coat_length as f32;
    let (base, across) = (sizes.base, sizes.across * 1.3);
    let high = sizes.deep * 1.12 + rise * 0.75;
    let (back, front) = (-sizes.rear * 1.02, sizes.front * 0.47);
    let low = -sizes.deep * 0.42;
    move |place: Vec2| {
        // Full nearly to its shoulders, rounding off to a point behind.
        let along = place.x;
        let fullness = (1.0 - (1.0 - along).powf(2.6)).max(0.0).sqrt()
            * (1.0 - 0.16 * ((along - 0.72).max(0.0) / 0.28).powi(2));
        let (up, out) = (place.y * std::f32::consts::FRAC_PI_2).sin_cos();
        // Its front edge goes in under the shield.
        let under = ((along - 0.8).max(0.0) / 0.2).powi(2);
        let (out, high) = (out * (1.0 - 0.12 * under), high * (1.0 - 0.52 * under));
        let arch = 1.0 - 0.12 * ((along - 0.55) / 0.55).powi(2);
        // Down into the line between the two.
        let seam = ((place.y - 0.9).max(0.0) / 0.1).powi(2) * high * 0.055;
        base + Vec3::new(
            across * fullness * out.max(0.0).powf(0.8),
            low * (1.0 - up) + (high * arch * fullness.powf(0.8) + low * (1.0 - fullness)) * up
                - seam,
            back + (front - back) * along,
        )
    }
}

fn cases(made: &mut Made, layout: &Layout, sizes: &Sizes) {
    let surface = case(layout, sizes);
    let turned = |place: Vec2| surface(place.yx());
    made.trunk.add_both(grid(turned, [8, 10]));
    let laid = super::super::super::laid::Laid {
        point: &surface,
        inside: sizes.base,
        step: Vec2::splat(0.01),
    };
    let mut grooves = Vec::new();
    for groove in 1..=GROOVES {
        let round = 0.2 + 0.68 * (groove as f32 - 0.5) / GROOVES as f32;
        let path: Vec<Vec2> = (0..=9)
            .map(|at| Vec2::new(0.1 + 0.84 * at as f32 / 9.0, round))
            .collect();
        let wide = sizes.across * 0.017;
        grooves.extend(laid.strip(
            &path,
            |share| wide * (share * 16.0 * (1.0 - share)).min(1.0),
            1.6,
        ));
    }
    made.paint_both(grooves, Paint::Shade(0.45));
    // The little plate between them, behind the shield.
    let front = surface(Vec2::new(0.985, 0.99));
    let size = sizes.across * 0.16;
    let plate = tube(
        &[
            (
                front + Vec3::new(0.0, -size * 0.1, -size * 1.9),
                size * 0.06,
                size * 0.1,
            ),
            (
                front + Vec3::new(0.0, 0.0, -size * 0.8),
                size * 0.55,
                size * 0.25,
            ),
            (
                front + Vec3::new(0.0, -size * 0.1, size * 0.4),
                size * 0.85,
                size * 0.25,
            ),
        ],
        Vec3::Y,
        8,
    );
    made.paint(plate, Paint::Shade(0.75));
}

fn head(made: &mut Made, layout: &Layout, middle: Vec3, half: Vec3) {
    made.trunk
        .add_shaped(Outline::new(&HEAD, middle, half).whole(Fine(7, 12)));
    let on = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z) * half;
    let side = Vec3::new(1.0, 0.35, 0.3);
    jaws::beads(made, &[(on(0.82, 0.1, 0.1), side, half.x * 0.17)]);
    let jaw = layout.parts.mandibles as f32;
    if jaw > 0.0 {
        jaws::mandibles(made, on(0.42, -0.35, 0.66), jaw, 1.0);
    }
    feelers::build(made, layout, Kind::Beetle, on(0.72, -0.05, 0.42));
    let horn = layout.parts.horn_length as f32;
    if layout.parts.horns == Horns::Beetle && horn > 0.0 {
        let at = |y: f32, z: f32| on(0.0, 0.1, 0.55) + Vec3::new(0.0, y, z) * horn;
        let curve = [
            at(-0.02, -0.12),
            at(0.12, 0.28),
            at(0.4, 0.55),
            at(0.8, 0.62),
        ];
        let rings: Vec<(Vec3, f32, f32)> = (0..=7)
            .map(|ring| {
                let share = ring as f32 / 7.0;
                let size = horn * 0.105 * (1.0 - share).powf(0.7).max(0.05);
                (on_curve(&curve, share), size, size * 1.15)
            })
            .collect();
        made.limbs.add_shaped(tube(&rings, Vec3::Y, 8));
    }
}
