//! What is on a person's face, laid on its skin where it is: calm eyes with a coloured
//! iris under a dark lash line, brows in the hair's colour, lips and the line between
//! them, nostrils, the hollows of the ears, and tusks.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Layout;

use super::super::person::{ear::Ear, head};
use super::super::{Shaped, Triangle, limb};
use super::{DARK, on_both, outwards, shade};
use crate::item_art::colours::Colours;
use crate::item_art::face_shape::{FaceCover, FaceShape, Features};
use crate::item_art::hand::Ends;

const GLINT: [u8; 3] = [246, 246, 242];
const TUSK: [u8; 3] = [226, 214, 186];

/// A place on a face: degrees round from the front, and up.
type Place = (f32, f32);

/// The opening of the left eye from its inner corner to its outer one, along its upper
/// and its lower lid.
const UPPER: [Place; 6] = [
    (14.0, -3.6),
    (18.0, -0.2),
    (23.0, 1.5),
    (28.5, 1.4),
    (33.5, 0.0),
    (38.0, -2.4),
];
const LOWER: [Place; 6] = [
    (14.0, -3.6),
    (18.0, -5.4),
    (23.0, -6.4),
    (28.5, -6.4),
    (33.5, -5.2),
    (38.0, -2.4),
];
const PUPIL: Place = (25.8, -2.0);

/// A brow's upper and lower edge, from beside the nose outwards.
const BROW: [[Place; 5]; 2] = [
    [
        (9.0, 11.0),
        (17.0, 12.2),
        (26.0, 12.6),
        (35.0, 11.4),
        (43.0, 8.4),
    ],
    [
        (9.5, 8.2),
        (17.0, 9.2),
        (26.0, 10.0),
        (35.0, 9.6),
        (43.0, 7.8),
    ],
];

/// The lips from the middle to the left corner: the upper's edge, the line between them
/// and the lower's edge.
const LIPS: [[Place; 4]; 3] = [
    [(0.0, -28.0), (5.0, -27.4), (11.0, -28.8), (17.0, -30.8)],
    [(0.0, -31.2), (5.0, -31.0), (11.0, -31.2), (17.0, -31.0)],
    [(0.0, -36.0), (5.0, -35.8), (11.0, -34.6), (17.0, -31.4)],
];

/// A person's face, with the hollows of its ears if they are not hidden under a hood
/// or long hair.
pub(super) fn build(details: &mut Shaped, layout: &Layout, colours: &Colours, ends: &Ends) {
    let Some(shape) = head::shape(layout) else {
        return;
    };
    let shape = shape.behind(ends.face);
    let skin = colours.skin;
    let mut add = |part: Vec<Triangle>, colour: [u8; 3]| {
        details.add_smooth(on_both(part));
        details.paint(colour);
    };
    let features = shape.features;
    let eye = |places: [Place; 6]| places.map(|place| features.eyes.at(place));
    let (upper, lower) = (eye(UPPER), eye(LOWER));
    add(strip(&shape, &upper, &lower, 2, 1.2), features.eyes.white);
    add(disc(&shape, PUPIL, 4.7, 2.0), features.eyes.iris);
    add(disc(&shape, PUPIL, 2.2, 2.7), DARK);
    add(glint(&shape), GLINT);
    add(strip(&shape, &eye(UPPER.map(lash)), &upper, 1, 3.0), DARK);
    add(
        strip(&shape, &lower, &eye(LOWER.map(under)), 1, 1.6),
        shade(skin, 0.72),
    );
    let [above, below] = brow(&features);
    add(strip(&shape, &above, &below, 1, 2.2), colours.hair);
    let [upper, line, lower] = &mouth(&features);
    let lips = lip(skin);
    add(strip(&shape, upper, line, 1, 1.2), shade(lips, 0.88));
    add(strip(&shape, line, lower, 1, 1.2), lips);
    let line_top = line.map(|(turn, rise)| (turn, rise + 0.45));
    let line_under = line.map(|(turn, rise)| (turn, rise - 0.45));
    add(
        strip(&shape, &line_top, &line_under, 1, 2.0),
        shade(lips, 0.42),
    );
    add(nostril(&shape), shade(skin, 0.35));
    if !ends.ears_hidden
        && let Some(ear) = Ear::of(layout)
    {
        add(ear.hollow(), shade(skin, 0.74));
    }
    if layout.parts.tusks > 0 && ends.face == FaceCover::None {
        add(tusk(&shape, layout.parts.tusks as f32), TUSK);
    }
}

/// The lash line above the upper lid, thickest over the pupil.
fn lash((turn, rise): Place) -> Place {
    let middle = 1.0 - ((turn - 26.0) / 14.0).powi(2);
    (
        turn + (turn - 26.0) * 0.06,
        rise + 0.7 + 0.9 * middle.max(0.0),
    )
}

/// A brow's two edges, over eyes as big as these.
fn brow(features: &Features) -> [[Place; 5]; 2] {
    let [thick, slope] = features.brows;
    let up = (features.eyes.at(UPPER[2]).1 - UPPER[2].1).max(0.0);
    let slope = slope.to_radians().tan();
    let place = |at: usize, share: f32| {
        let ((_, above), (turn, below)) = (BROW[0][at], BROW[1][at]);
        let rise = below + (above - below) * share;
        (turn, rise + up + slope * (turn - 26.0))
    };
    [thick, 0.0].map(|share| std::array::from_fn(|at| place(at, share)))
}

/// The lips' three lines, as broad and as full as these.
fn mouth(features: &Features) -> [[Place; 4]; 3] {
    let [broad, full] = features.lips;
    let place = |row: usize, at: usize| {
        let ((turn, rise), line) = (LIPS[row][at], LIPS[1][at].1);
        (turn * broad, line + (rise - line) * full)
    };
    std::array::from_fn(|row| std::array::from_fn(|at| place(row, at)))
}

/// The edge of the lower lid.
fn under((turn, rise): Place) -> Place {
    (turn, rise - 0.8)
}

/// Lips: the skin's colour, redder.
fn lip([r, g, b]: [u8; 3]) -> [u8; 3] {
    [(r, 0.94), (g, 0.79), (b, 0.79)].map(|(c, share)| (f32::from(c) * share) as u8)
}

/// A strip of the face between two lines of as many places, `off` the skin.
fn strip<const N: usize>(
    shape: &FaceShape,
    above: &[Place; N],
    below: &[Place; N],
    rows: usize,
    off: f32,
) -> Vec<Triangle> {
    let at = |column: usize, row: usize| {
        let (above, below) = (Vec2::from(above[column]), Vec2::from(below[column]));
        let place = above.lerp(below, row as f32 / rows as f32);
        shape.on(place.x, place.y, off)
    };
    let mut faces = Vec::new();
    for column in 0..N - 1 {
        for row in 0..rows {
            let [a, b] = [at(column, row), at(column + 1, row)];
            let [c, d] = [at(column, row + 1), at(column + 1, row + 1)];
            for face in [[a, c, d], [a, d, b]] {
                // Nothing where the two lines meet.
                if (face[1] - face[0]).cross(face[2] - face[0]).length() > 0.01 {
                    faces.push(face);
                }
            }
        }
    }
    faces
}

/// A round spot this many degrees across from its middle, no higher than the upper lid.
fn disc(shape: &FaceShape, middle: Place, half: f32, off: f32) -> Vec<Triangle> {
    const ROUND: usize = 8;
    let rim = |at: usize| {
        let (sin, cos) = (at as f32 / ROUND as f32 * TAU).sin_cos();
        let rise = middle.1 + sin * half * 0.9;
        on_eye(shape, (middle.0 + cos * half, rise.min(1.4)), off)
    };
    let out = on_eye(shape, middle, off + 5.0) - on_eye(shape, middle, off);
    let centre = on_eye(shape, middle, off + 0.4);
    (0..ROUND)
        .map(|at| outwards([rim(at), rim(at + 1), centre], out))
        .collect()
}

/// A place on a plain face's eye, on this one's.
fn on_eye(shape: &FaceShape, place: Place, off: f32) -> Vec3 {
    let (turn, rise) = shape.features.eyes.at(place);
    shape.on(turn, rise, off)
}

fn glint(shape: &FaceShape) -> Vec<Triangle> {
    let at = |turn: f32, rise: f32| on_eye(shape, (PUPIL.0 + turn, PUPIL.1 + rise), 3.6);
    let face = [at(0.4, 0.8), at(2.2, 0.8), at(1.3, 2.5)];
    vec![outwards(face, Vec3::Z)]
}

/// The left nostril, under the wing of the nose.
fn nostril(shape: &FaceShape) -> Vec<Triangle> {
    let at = |turn: f32, rise: f32| shape.on(turn, rise, 1.0);
    let [a, b] = [at(2.6, -20.2), at(9.0, -19.6)];
    let [c, d] = [at(3.4, -21.6), at(8.0, -21.4)];
    vec![[a, c, d], [a, d, b]]
}

/// The left tusk, up from the lower lip.
fn tusk(shape: &FaceShape, long: f32) -> Vec<Triangle> {
    let thick = shape.features.tusks;
    let long = long * thick;
    let root = shape.on(14.0 * shape.features.lips[0].sqrt(), -34.0, 0.0);
    let mut faces = Vec::new();
    let path = [
        (root, 5.5),
        (root + Vec3::new(long * 0.1, long * 0.5, long * 0.24), 4.5),
        (root + Vec3::new(long * 0.16, long, long * 0.2), 1.2),
    ];
    limb(&mut faces, &path.map(|(at, round)| (at, round * thick)));
    faces
}
