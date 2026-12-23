//! A bird's eyes: at the sides of its head with a coloured iris; a hunter's under a
//! ridge, scowling; an owl's great ones to the front, each in a disc of short feathers.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Layout;
use shared::sheet::{Face as Marking, Marks};

use super::super::{Shaped, Triangle, blob, details};
use super::kinds::Kind;
use details::{Face, Look, on_both, shade};

/// Corners round a disc.
const ROUND: usize = 14;

pub(super) fn build(
    all: &mut Shaped,
    layout: &Layout,
    face: &Face,
    (coat, marks): ([u8; 3], Option<Marks>),
) {
    let eye = &Kind::of(layout).eye;
    let hood = marks.filter(|marks| marks.hood || marks.face == Marking::Whole);
    let head = hood.map_or(coat, |marks| marks.colour);
    let size = eye.size / 0.78;
    let mut look = Look {
        place: (0.2, 20.0, 0.25, size),
        ahead: 0.25,
        lids: eye.ring.unwrap_or(shade(head, 0.35)),
        iris: Some(eye.iris),
    };
    if eye.brow {
        look.place = (0.2, 16.0, 0.5, size);
        look.ahead = 0.55;
    }
    if eye.disc {
        look.place = (0.34, 12.0, 0.85, size);
        look.ahead = 1.6;
        disc(all, face, &look, coat, hood.map(|marks| marks.colour));
        details::eyes(all, face, &look, face.long * 0.065);
        return;
    }
    details::eyes(all, face, &look, 0.0);
    if eye.brow {
        let spot = details::eye_spot(face, &look);
        let half = size * face.long;
        let up = face.way(0.0, 1.0, 0.0);
        let mut ridge = Vec::new();
        blob(
            &mut ridge,
            spot.at + up * half * 0.95 - spot.out * half * 0.1,
            Vec3::new(half * 0.62, half * 0.34, half * 1.5),
        );
        all.add_smooth(on_both(ridge));
        all.paint(shade(head, 0.82));
    }
}

/// The feathers round an owl's eye, lying on its face, the two meeting in the middle of
/// it: pale, darker by the eye, with a dark rim.
fn disc(all: &mut Shaped, face: &Face, look: &Look, coat: [u8; 3], pale: Option<[u8; 3]>) {
    let (share, turn, front, _) = look.place;
    let from = face.inside(share);
    let (up, across) = turn.to_radians().sin_cos();
    let to = Vec3::new(across, up, front) / Vec2::new(across, front).length();
    let circle = |size: f32, off: f32| -> Vec<(Vec3, Vec3)> {
        (0..ROUND)
            .map(|at| {
                let (sin, cos) = (at as f32 / ROUND as f32 * TAU).sin_cos();
                // Across is square to where it looks, level.
                let side = Vec3::new(to.z, 0.0, -to.x) * cos;
                let way = to + (side + Vec3::Y * sin * 1.15) * size;
                let spot = face.on(from, face.way(way.x.max(0.02), way.y, way.z));
                (spot.off(off * face.long), spot.out)
            })
            .collect()
    };
    let ring = |outer: &[(Vec3, Vec3)], inner: &[(Vec3, Vec3)]| -> Vec<Triangle> {
        (0..ROUND)
            .flat_map(|at| {
                let next = (at + 1) % ROUND;
                let ((a, out), (b, _)) = (outer[at], outer[next]);
                let ((c, _), (d, _)) = (inner[next], inner[at]);
                [[a, b, c], [a, c, d]].map(|face| (face, out))
            })
            .filter(|([a, b, c], _)| (*b - *a).cross(*c - *a).length() > 0.01)
            .map(|(face, out)| details::outwards(face, out))
            .collect()
    };
    let circles = [
        circle(0.99, -0.03),
        circle(0.93, 0.065),
        circle(0.85, 0.09),
        circle(0.42, 0.075),
        circle(0.0, 0.065),
    ];
    let inside = pale.unwrap_or(lighter(coat));
    let colours = [
        shade(coat, 0.62),
        shade(coat, 0.62),
        inside,
        shade(inside, 0.8),
    ];
    let parts = (circles.windows(2)).map(|pair| ring(&pair[0], &pair[1]));
    for (part, colour) in parts.zip(colours) {
        all.add_smooth(on_both(part));
        all.paint(colour);
    }
}

/// Half way to white.
fn lighter(colour: [u8; 3]) -> [u8; 3] {
    colour.map(|value| value / 2 + 118)
}
