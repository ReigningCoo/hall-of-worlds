//! Its markings by how far along it and how far round they are: a pale belly up to one
//! clean line, bars across its back, a trout's spots, an eel's mottling.

use bevy::prelude::*;
use shared::body::Layout;
use shared::sheet::Marks;

use super::super::marks::noise;
use super::Line;
use super::kinds::Is;

/// How many bars and rows of spots there would be from its tail to its nose.
const FISH_BARS: f32 = 11.0;
const SHARK_BARS: f32 = 17.0;
const SPOTS: f32 = 14.0;
/// How far round from one spot to the next, in radians.
const SPOTS_ROUND: f32 = 0.5;
/// Behind its gills.
const HEAD: f32 = 0.79;

pub(in crate::item_art::body) struct Places(Line);

impl Places {
    pub(in crate::item_art::body) fn of(layout: &Layout) -> Self {
        Places(Line::of(layout))
    }

    pub(in crate::item_art::body) fn marked(&self, marks: &Marks, at: Vec3) -> bool {
        let line = &self.0;
        let along = (at - line.axes.at(0.0)).dot(line.axes.along) / line.long;
        let oval = line.oval(along.clamp(0.0, 1.0));
        let up = (at - oval.at).dot(oval.top) / oval.up.max(1.0);
        // How far round from the top.
        let round = (at.x / oval.across.max(1.0)).atan2(up);
        let is = line.kind.is;
        if marks.stripes {
            let (bars, down) = match is {
                Is::Shark => (SHARK_BARS, 0.05),
                _ => (FISH_BARS, -0.55),
            };
            let bar = (along * bars).rem_euclid(1.0) - 0.5;
            // Narrowing to a point down the side.
            let wide = 0.25 * ((up - down) / (1.0 - down) * 1.8).clamp(0.0, 1.0);
            return (0.06..HEAD).contains(&along) && bar.abs() < wide;
        }
        if marks.spots {
            return match is {
                Is::Eel => noise(at / (line.deep * 0.95), 7) > 0.53,
                _ => spotted(along * SPOTS, round / SPOTS_ROUND) && up > -0.25,
            };
        }
        marks.belly && up < pale_to(is, along)
    }
}

/// How high up its side its belly's pale colour comes.
fn pale_to(is: Is, along: f32) -> f32 {
    match is {
        // Up over the jaw to the mouth.
        Is::Fish => -0.22 + 0.1 * (along * 5.0).sin(),
        Is::Eel => -0.3,
        Is::Shark => -0.2 + 0.09 * (along * 13.0).sin() - 0.25 * ((along - 0.9) / 0.1).max(0.0),
    }
}

/// Round spots in uneven rows.
fn spotted(along: f32, round: f32) -> bool {
    let row = round.round();
    let along = along + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
    let spot = along.round();
    let moved = |seed: u32| noise(Vec3::new(spot * 1.7, row.abs() * 1.7, 0.5), seed) - 0.5;
    let from = Vec2::new(along - spot - moved(3) * 0.4, round - row - moved(9) * 0.4);
    from.length() < 0.3 && spot > 0.0 && along < SPOTS * HEAD
}
