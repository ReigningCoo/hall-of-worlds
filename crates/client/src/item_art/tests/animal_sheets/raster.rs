//! Drawing a sheet: each row's model from each place, lit from above and in front of
//! whoever looks, nearer faces over further ones, faces turned away left out as the
//! game leaves them out.

use std::f32::consts::PI;
use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::model::{Face, built, head_of};
use crate::item_art::Look;

/// A drawing's side in pixels, and how many times finer it is worked out.
const SIDE: usize = 300;
const FINER: usize = 2;
/// How far from above it is seen.
const TILT: f32 = 0.2;
/// Each place it is seen from, as a turn from facing whoever looks, and the moment
/// of its walk: its side, front and rear, from three-quarters behind and in front,
/// then walking, from the side and behind.
const VIEWS: [(f32, Option<f32>); 8] = [
    (PI / 2.0, None),
    (0.0, None),
    (PI, None),
    (2.4, None),
    (0.75, None),
    (PI / 2.0, Some(0.1)),
    (2.4, Some(0.35)),
    (PI / 2.0, Some(0.6)),
];

/// What a sheet shows of each animal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Shown {
    Whole,
    Legs,
    Head,
}

/// Close up on the legs instead: the end of the body looked at, too (the fore end if it
/// is true), as large as the half of it nearest the ground.
const LEG_VIEWS: [(f32, Option<f32>, bool); 8] = [
    (PI / 2.0, None, false),
    (PI / 2.0, None, true),
    (0.0, None, true),
    (PI, None, false),
    (2.4, None, false),
    (0.75, None, true),
    (PI / 2.0, Some(0.1), false),
    (PI / 2.0, Some(0.1), true),
];

/// Close up on the head instead: its side, turning to the front, then from behind.
const HEAD_TURNS: [f32; 8] = [PI / 2.0, 1.15, 0.75, 0.35, 0.0, -0.75, 2.4, PI];

/// What a close-up is on.
#[derive(Clone, Copy)]
enum Close {
    Legs { fore: bool },
    Around { middle: Vec3, across: f32 },
}

/// Pixels in rows, each a light's red, green and blue.
pub(super) struct Sheet {
    wide: usize,
    pixels: Vec<Vec3>,
}

pub(super) fn sheet(rows: &[(String, Look)], shown: Shown) -> Sheet {
    let wide = SIDE * VIEWS.len();
    let mut sheet = Sheet {
        wide,
        pixels: vec![Vec3::ZERO; wide * SIDE * rows.len()],
    };
    for (row, (_, look)) in rows.iter().enumerate() {
        let built = built(look);
        let views = match shown {
            Shown::Whole => VIEWS.map(|(turn, walking)| (turn, walking, None)),
            Shown::Legs => {
                LEG_VIEWS.map(|(turn, walking, fore)| (turn, walking, Some(Close::Legs { fore })))
            }
            Shown::Head => {
                let close = head_of(look).map(|(middle, across)| Close::Around { middle, across });
                HEAD_TURNS.map(|turn| (turn, None, close))
            }
        };
        for (column, (turn, walking, close)) in views.into_iter().enumerate() {
            let drawn = drawing(built.faces(walking), turn, close);
            for y in 0..SIDE {
                let from = (row * SIDE + y) * wide + column * SIDE;
                sheet.pixels[from..from + SIDE].copy_from_slice(&drawn[y * SIDE..(y + 1) * SIDE]);
            }
        }
    }
    sheet
}

/// One model from one place, as large as fits whichever way it is turned, or close up
/// on part of it.
fn drawing(mut faces: Vec<Face>, turn: f32, close: Option<Close>) -> Vec<Vec3> {
    let view = Quat::from_rotation_x(TILT) * Quat::from_rotation_y(turn);
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for corner in faces.iter().flat_map(|face| face.corners) {
        (low, high) = (low.min(corner), high.max(corner));
    }
    let mut middle = (low + high) / 2.0;
    let side = SIDE * FINER;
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
    (0..SIDE * SIDE)
        .map(|at| {
            let (x, y) = (at % SIDE * FINER, at / SIDE * FINER);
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
    pub(super) fn save(&self, path: &Path) {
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
