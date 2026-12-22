//! A large open basket woven of straw, upright against the beast and its outer side
//! sloping in to its foot.

use bevy::prelude::*;

use super::shapes::{lid, oblong, wall};
use super::{Hold, Parts, Stuff};

/// Points round it, and courses of weaving up it.
const ROUND: usize = 16;
const COURSES: usize = 6;
/// How wide its foot is, as a share of its mouth.
const FOOT: f32 = 0.74;
/// How thick its rim is and how far down inside its floor shows, as shares of its
/// height.
const RIM: f32 = 0.07;
const DEEP: f32 = 0.45;

/// A basket with its mouth's middle at `mouth`; `half` is its half length (z), half
/// height and half width (x).
pub(in crate::item_art) fn basket(parts: &mut Parts, mouth: Vec3, half: Vec3) {
    let tall = half.y * 2.0;
    // A ring this share of the way down, grown by this much.
    let ring = |down: f32, more: f32| {
        let wide = 1.0 + (FOOT - 1.0) * down;
        let inward = Vec3::X * mouth.x.signum() * half.x * (1.0 - wide);
        let middle = mouth - Vec3::Y * down * tall - inward;
        oblong::<ROUND>(
            middle,
            Vec3::X * (half.x * wide + more),
            Vec3::Z * (half.z * wide + more),
        )
    };
    let thick = tall * RIM;
    // Woven: light and dark turn about, round it and up it.
    for course in 0..COURSES {
        let down = |at: usize| at as f32 / COURSES as f32;
        let faces = wall(
            [&ring(down(course), 0.0), &ring(down(course + 1), 0.0)],
            true,
        );
        for (at, face) in faces.chunks(2).enumerate() {
            let stuff = match (at + course) % 2 {
                0 => Stuff::Straw,
                _ => Stuff::DarkStraw,
            };
            parts.of(stuff, Hold::Trunk).extend(face);
        }
    }
    let straw = parts.of(Stuff::Straw, Hold::Trunk);
    lid(straw, &ring(1.0, 0.0), Vec3::NEG_Y);
    // The rim, rolled over.
    let out = thick * 0.6;
    straw.extend(wall([&ring(0.09, 0.0), &ring(0.05, out)], true));
    straw.extend(wall([&ring(0.05, out), &ring(-0.03, out)], true));
    straw.extend(mouth_of(&ring(-0.03, out), &ring(-0.03, -out)));
    let inside = parts.of(Stuff::DarkStraw, Hold::Trunk);
    inside.extend(wall([&ring(-0.03, -out), &ring(DEEP, -out)], false));
    lid(inside, &ring(DEEP, -out), Vec3::Y);
}

/// The flat top of a rim between its outer ring and its inner one.
fn mouth_of(outer: &[Vec3], inner: &[Vec3]) -> Vec<super::Triangle> {
    let mut triangles = Vec::new();
    for at in 0..outer.len() {
        let next = (at + 1) % outer.len();
        let face = [outer[at], outer[next], inner[next], inner[at]];
        super::shapes::quad(&mut triangles, face, Vec3::Y);
    }
    triangles
}
