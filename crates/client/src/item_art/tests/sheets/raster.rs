//! Drawing a sheet: each row's model from each place, lit from above and in front of
//! whoever looks, nearer faces over further ones, faces turned away left out as the
//! game leaves them out.

use std::f32::consts::PI;
use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::model::{Face, built, foot_of, hand_of, head_of, trunk_of};
use crate::animation::Moment::{self, Flying, Reaching, Rest, Sitting, Standing, Walking};
use crate::item_art::Look;

/// A drawing's side in pixels, unless `HOW_DEBUG_SHEETS_SIDE` says otherwise, and how
/// many times finer it is worked out.
const SIDE: usize = 300;
const FINER: usize = 2;
/// How far from above it is seen.
const TILT: f32 = 0.2;
/// Each place it is seen from, as a turn from facing whoever looks, and the moment
/// of its walk: its side, front and rear, from three-quarters behind and in front,
/// then walking, from the side and behind.
const VIEWS: [(f32, Moment); 8] = [
    (PI / 2.0, Standing),
    (0.0, Standing),
    (PI, Standing),
    (2.4, Standing),
    (0.75, Standing),
    (PI / 2.0, Walking(0.1)),
    (2.4, Walking(0.35)),
    (PI / 2.0, Walking(0.6)),
];

/// The same of any other creature, with how far from above it is seen: its side, front and
/// rear, from three-quarters behind and in front, from above, walking, then flying (its
/// wings low, high and from above).
const CREATURE_VIEWS: [(f32, f32, Moment); 10] = [
    (PI / 2.0, TILT, Standing),
    (0.0, TILT, Standing),
    (PI, TILT, Standing),
    (2.4, TILT, Standing),
    (0.75, TILT, Standing),
    (PI / 2.0, 1.2, Standing),
    (PI / 2.0, TILT, Walking(0.1)),
    (0.75, TILT, Flying(0.75)),
    (0.75, TILT, Flying(0.25)),
    (2.4, 0.9, Flying(0.5)),
];

/// What a sheet shows of each animal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::item_art::tests) enum Shown {
    Whole,
    /// Whole, from the places other creatures are seen from.
    Creature,
    Legs,
    Head,
    /// From the knees to the chin, a people's.
    Trunk,
    /// A people's hands, one and then the other.
    Hands,
    Feet,
}

/// Close up on the legs instead: the end of the body looked at, too (the fore end if it
/// is true), as large as the half of it nearest the ground.
const LEG_VIEWS: [(f32, Moment, bool); 8] = [
    (PI / 2.0, Standing, false),
    (PI / 2.0, Standing, true),
    (0.0, Standing, true),
    (PI, Standing, false),
    (2.4, Standing, false),
    (0.75, Standing, true),
    (PI / 2.0, Walking(0.1), false),
    (PI / 2.0, Walking(0.1), true),
];

/// Close up on the head instead: its side, turning to the front, then from behind.
const HEAD_TURNS: [f32; 8] = [PI / 2.0, 1.15, 0.75, 0.35, 0.0, -0.75, 2.4, PI];

/// Close up on the hands: the right from outside, turning to the front, inside and
/// behind it, then the left.
const HAND_TURNS: [f32; 8] = [PI / 2.0, 0.75, 0.0, 2.6, -PI / 2.0, -0.75, 0.0, -2.6];

/// Close up on the feet: from the side, turning to the front, and from behind.
const FOOT_TURNS: [f32; 6] = [PI / 2.0, 1.1, 0.5, 0.0, 2.4, PI];

/// What a close-up is on.
#[derive(Clone, Copy)]
enum Close {
    Legs { fore: bool },
    Around { middle: Vec3, across: f32 },
}

/// Pixels in rows, each a light's red, green and blue.
pub(in crate::item_art::tests) struct Sheet {
    wide: usize,
    pixels: Vec<Vec3>,
}

pub(in crate::item_art::tests) fn sheet(rows: &[(String, Look)], shown: Shown) -> Sheet {
    let one = (std::env::var("HOW_DEBUG_SHEETS_SIDE").ok())
        .map_or(SIDE, |side| side.parse().expect("pixels"));
    let reaching = (std::env::var("HOW_DEBUG_SHEETS_REACHING").ok())
        .map(|raised| raised.parse().expect("radians"));
    let columns = match shown {
        Shown::Creature => CREATURE_VIEWS.len(),
        _ => VIEWS.len(),
    };
    let wide = one * columns;
    let mut sheet = Sheet {
        wide,
        pixels: vec![Vec3::ZERO; wide * one * rows.len()],
    };
    for (row, (_, look)) in rows.iter().enumerate() {
        let built = built(look);
        let views: Vec<View> = match shown {
            Shown::Creature => (CREATURE_VIEWS.iter())
                .map(|&(turn, tilt, moment)| (turn, tilt, moment, None))
                .collect(),
            shown => (views_of(look, shown).into_iter())
                .map(|(turn, moment, close)| (turn, TILT, moment, close))
                .collect(),
        };
        for (column, (turn, tilt, moment, close)) in views.into_iter().enumerate() {
            // Sat down or its arms raised where it would stand, if asked.
            let moment = match moment {
                Standing if let Some(raised) = reaching => Reaching(raised),
                Standing if super::on("HOW_DEBUG_SHEETS_SITTING") => Sitting,
                moment => moment,
            };
            let drawn = drawing(built.faces(moment), (turn, tilt), close, one);
            for y in 0..one {
                let from = (row * one + y) * wide + column * one;
                sheet.pixels[from..from + one].copy_from_slice(&drawn[y * one..(y + 1) * one]);
            }
        }
    }
    sheet
}

/// Where a drawing is seen from (turned, and from above), at what moment, and what it is
/// close up on.
type View = (f32, f32, Moment, Option<Close>);

/// The places an animal or a people is seen from.
fn views_of(look: &Look, shown: Shown) -> [(f32, Moment, Option<Close>); 8] {
    match shown {
        Shown::Whole | Shown::Creature => VIEWS.map(|(turn, moment)| (turn, moment, None)),
        Shown::Legs => {
            LEG_VIEWS.map(|(turn, moment, fore)| (turn, moment, Some(Close::Legs { fore })))
        }
        Shown::Trunk => {
            let close = trunk_of(look).map(|(middle, across)| Close::Around { middle, across });
            VIEWS.map(|(turn, moment)| (turn, moment, close))
        }
        Shown::Hands => std::array::from_fn(|at| {
            let close = hand_of(look, at < 4);
            let close = close.map(|(middle, across)| Close::Around { middle, across });
            (HAND_TURNS[at], Standing, close)
        }),
        Shown::Feet => std::array::from_fn(|at| {
            let close = foot_of(look).map(|(middle, across)| Close::Around { middle, across });
            match FOOT_TURNS.get(at) {
                Some(&turn) => (turn, Standing, close),
                None => (PI / 2.0, Walking(0.1 + 0.5 * (at - 6) as f32), close),
            }
        }),
        Shown::Head => {
            let close = head_of(look).map(|(middle, across)| Close::Around { middle, across });
            // Not stooping, so it stays where it is looked for.
            HEAD_TURNS.map(|turn| (turn, Rest, close))
        }
    }
}

/// One model from one place, as large as fits whichever way it is turned, or close up
/// on part of it.
fn drawing(
    mut faces: Vec<Face>,
    (turn, tilt): (f32, f32),
    close: Option<Close>,
    one: usize,
) -> Vec<Vec3> {
    let view = Quat::from_rotation_x(tilt) * Quat::from_rotation_y(turn);
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for corner in faces.iter().flat_map(|face| face.corners) {
        (low, high) = (low.min(corner), high.max(corner));
    }
    let mut middle = (low + high) / 2.0;
    let side = one * FINER;
    let mut scale = side as f32 * 0.95 / (high - low).max_element();
    if let Some(Close::Around {
        middle: about,
        across,
    }) = close
    {
        middle = about;
        scale = side as f32 / across;
    }
    if let Some(Close::Legs { fore }) = close {
        let tall = high.y - low.y;
        let feet = (faces.iter().flat_map(|face| face.corners))
            .filter(|corner| corner.y < low.y + tall * 0.05)
            .map(|corner| corner.z);
        let end = match fore {
            true => feet.fold(f32::MIN, f32::max) - tall * 0.05,
            false => feet.fold(f32::MAX, f32::min) + tall * 0.05,
        };
        middle = Vec3::new(middle.x, low.y + tall * 0.24, end);
        scale = side as f32 / (tall * 0.5);
    }
    let half = side as f32 / 2.0;
    let mut pixels = vec![Vec3::splat(0.62); side * side];
    let mut depths = vec![f32::MIN; side * side];
    for face in &mut faces {
        face.corners = face.corners.map(|corner| {
            let seen = view * (corner - middle) * scale;
            Vec3::new(seen.x + half, half - seen.y, seen.z)
        });
        face.normals = face.normals.map(|normal| view * normal);
        fill(&mut pixels, &mut depths, side, face);
    }
    (0..one * one)
        .map(|at| {
            let (x, y) = (at % one * FINER, at / one * FINER);
            let sum = (0..FINER * FINER)
                .map(|sub| pixels[(y + sub / FINER) * side + x + sub % FINER])
                .sum::<Vec3>();
            sum / (FINER * FINER) as f32
        })
        .collect()
}

/// Draws a triangle where it is nearest, if it faces whoever looks.
fn fill(pixels: &mut [Vec3], depths: &mut [f32], side: usize, face: &Face) {
    let [a, b, c] = face.corners;
    let twice = |p: Vec3, q: Vec3, r: Vec2| (q - p).truncate().perp_dot(r - p.truncate());
    let whole = twice(a, b, c.truncate());
    // The picture's rows run down, so a face towards whoever looks goes round the
    // other way.
    if whole >= 0.0 {
        return;
    }
    let low = a.min(b).min(c).max(Vec3::ZERO);
    let high = a.max(b).max(c).min(Vec3::splat(side as f32 - 1.0));
    for y in low.y as usize..=high.y.max(0.0) as usize {
        for x in low.x as usize..=high.x.max(0.0) as usize {
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let share = [twice(b, c, at), twice(c, a, at), twice(a, b, at)].map(|s| s / whole);
            if share.iter().any(|share| *share < 0.0) {
                continue;
            }
            let depth = a.z * share[0] + b.z * share[1] + c.z * share[2];
            let pixel = y * side + x;
            if depth <= depths[pixel] {
                continue;
            }
            depths[pixel] = depth;
            let [p, q, r] = face.normals;
            let normal = (p * share[0] + q * share[1] + r * share[2]).normalize_or(Vec3::Z);
            let lit = |way: Vec3| normal.dot(way.normalize()).max(0.0);
            let (above, beside) = (
                lit(Vec3::new(-0.45, 0.75, 0.5)),
                lit(Vec3::new(0.7, 0.1, 0.7)),
            );
            pixels[pixel] = face.colour * (0.22 + 0.9 * above + 0.25 * beside);
        }
    }
}

impl Sheet {
    pub(in crate::item_art::tests) fn save(&self, path: &Path) {
        let bytes: Vec<u8> = (self.pixels.iter())
            .flat_map(|light| {
                Color::linear_rgb(light.x, light.y, light.z)
                    .to_srgba()
                    .to_u8_array()
            })
            .collect();
        let size = Extent3d {
            width: self.wide as u32,
            height: (self.pixels.len() / self.wide) as u32,
            depth_or_array_layers: 1,
        };
        let format = TextureFormat::Rgba8UnormSrgb;
        let usage = RenderAssetUsages::MAIN_WORLD;
        Image::new(size, TextureDimension::D2, bytes, format, usage)
            .try_into_dynamic()
            .expect("a picture")
            .save(path)
            .expect("saved");
    }
}
