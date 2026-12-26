//! A bat's wings: thin skin from the shoulder over the arm and three long fingers to the
//! ankle, its edge drawn in between them, with the bones showing as ridges and a hooked
//! thumb at the wrist. Folded along the body and opened as a bird's feathers are, by the
//! same bones (`wing.rs`).

use bevy::prelude::*;
use shared::body::{Layout, Side};

use super::super::Shaped;
use super::super::shaped::WingShare;
use super::folded::{Flank, Places};
use super::kinds::Kind;
use super::sheet::{BELOW, Point, Sheet, quad};
use super::wing::{ALL, Column, ON_ARM, ON_FOREARM};
use crate::common::rig::WingBone::{self, Arm, Forearm};

/// Rows of points from the front edge to the hind one.
const ROWS: [f32; 6] = [0.0, 0.18, 0.36, 0.58, 0.8, 1.0];
const UNDER: [usize; 3] = [0, 3, 5];

/// The columns its fingers are on: the fifth from the wrist, the fourth and the third,
/// along its front edge.
const FINGERS: [usize; 3] = [ON_ARM + ON_FOREARM, ON_ARM + ON_FOREARM + 3, ALL];
/// How far its edge is drawn in between two of them, and between the last and the ankle.
const DRAWN_IN: [f32; 2] = [0.2, 0.26];

/// How thick the skin, the forearm and a finger's ends are, in the chest's half width.
const THICK: f32 = 0.02;
const FOREARM: f32 = 0.085;
const FINGER: [f32; 2] = [0.055, 0.02];

/// How light the skin and the bones are, in shares of its colour, and the claws.
const SKIN: [u8; 2] = [236, 214];
const BONE: u8 = 255;
const CLAW: u8 = 90;

/// How much shorter a line down the skin is this many columns from the body.
fn drawn_in(feather: f32) -> f32 {
    let mut from = 0;
    for (at, to) in FINGERS.into_iter().enumerate() {
        if feather <= to as f32 {
            let on = (feather - from as f32) / (to - from) as f32;
            return 1.0 - DRAWN_IN[usize::from(at == 0)] * (on * std::f32::consts::PI).sin();
        }
        from = to;
    }
    1.0
}

pub(super) fn build(wings: &mut Shaped, layout: &Layout) {
    let flank = Flank::of(layout);
    let wing = &Kind::of(layout).wing;
    let places = Places::of(wing);
    let half = flank.half.x;
    let columns: Vec<Vec<Point>> = (0..=ALL * 2)
        .map(|at| {
            let feather = at as f32 / 2.0;
            let column = Column::at(feather, wing, &places);
            let long = drawn_in(feather);
            ROWS.map(|row| column.point(&flank, row * long)).to_vec()
        })
        .collect();
    let mut rods: Vec<(Vec<(Point, f32)>, u8)> = Vec::new();
    let [shoulder, elbow, wrist] = [places.shoulder, places.elbow, places.wrist];
    for (from, to, bone) in [(shoulder, elbow, Arm), (elbow, wrist, Forearm)] {
        let along = [0.0, 0.5, 1.0].map(|on| {
            let point = on_bone(&flank, from.lerp(to, on), bone);
            (point, half * FOREARM)
        });
        rods.push((along.to_vec(), BONE));
    }
    for finger in FINGERS {
        let column = Column::at(finger as f32, wing, &places);
        let along = [0.0, 0.33, 0.66, 0.98].map(|on| {
            let wide = FINGER[0] + (FINGER[1] - FINGER[0]) * on;
            (column.point(&flank, on), half * wide)
        });
        rods.push((along.to_vec(), BONE));
    }
    rods.push((thumb(&flank, wrist), CLAW));
    for side in Side::BOTH {
        let over = |point: &Point| mirrored(point, side);
        let sheet = (columns.iter()).map(|column| column.iter().map(over).collect());
        Sheet(sheet.collect()).add(wings, half * THICK, (&UNDER, BELOW), |column, _| {
            // Slack in the middle of each fold.
            SKIN[(column / 3) % 2]
        });
        for (along, light) in &rods {
            let along: Vec<_> = along.iter().map(|(at, wide)| (over(at), *wide)).collect();
            rod(wings, &along, *light);
        }
    }
}

fn on_bone(flank: &Flank, place: Vec2, bone: WingBone) -> Point {
    let (at, out) = flank.on(place, 0.0);
    let share = Some(WingShare {
        side: Side::Left,
        pair: 0,
        from: Some(bone),
        to: bone,
        share: 0.0,
    });
    Point { at, out, share }
}

/// Forwards and out from the wrist, hooked down.
fn thumb(flank: &Flank, wrist: Vec2) -> Vec<(Point, f32)> {
    let half = flank.half.x;
    let root = on_bone(flank, wrist, Forearm);
    [(0.0, 0.0, 0.05), (0.2, 0.12, 0.045), (0.36, 0.04, 0.008)]
        .map(|(on, up, wide)| {
            let at = root.at + (Vec3::Z * on + root.out * on * 0.5 + Vec3::Y * up) * half;
            (Point { at, ..root }, wide * half)
        })
        .to_vec()
}

fn mirrored(point: &Point, side: Side) -> Point {
    let over = |at: Vec3| at.with_x(at.x * side.sign() as f32);
    Point {
        at: over(point.at),
        out: over(point.out),
        share: point.share.map(|share| WingShare { side, ..share }),
    }
}

/// A round bone through these points, four-sided.
fn rod(wings: &mut Shaped, along: &[(Point, f32)], light: u8) {
    let last = along.len() - 1;
    let rings: Vec<[Point; 4]> = (along.iter().enumerate())
        .map(|(at, (point, wide))| {
            let way = along[(at + 1).min(last)].0.at - along[at.saturating_sub(1)].0.at;
            let out = (point.out - way * point.out.dot(way) / way.length_squared().max(0.01))
                .normalize_or(point.out);
            let across = way.cross(out).normalize_or(Vec3::X);
            [out, across, -out, -across].map(|out| Point {
                at: point.at + out * *wide,
                out,
                share: point.share,
            })
        })
        .collect();
    for pair in rings.windows(2) {
        for at in 0..4 {
            let next = (at + 1) % 4;
            quad(
                wings,
                [pair[0][at], pair[0][next], pair[1][next], pair[1][at]],
                light,
            );
        }
    }
}
