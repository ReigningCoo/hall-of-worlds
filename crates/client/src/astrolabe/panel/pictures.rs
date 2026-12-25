//! The panel's pictures, drawn in code once each: runes from the shared
//! strokes and the Astrolabe's own handprints, gold between black edges.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use shared::hall::{GLYPH_HEIGHT, GLYPH_WIDTH, GateCode, RUNE_STROKES, SEPARATOR_STROKES};

use crate::astrolabe::hands::HAND;
use crate::astrolabe::shape::{GOLD, Rgb, STONE};
use crate::common::rune_picture;
use crate::dom::Pictures;
use crate::widgets::INK;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum PanelPicture {
    Rune(u8, RuneLook),
    /// A place for a rune with none in it.
    Empty,
    Hand {
        left: bool,
    },
    /// A planet's name in runes.
    Name(GateCode),
}

/// Told apart by shape as well as colour: a glow, none, a hollow line, and a
/// glow in a frame (the button's own, `class="stone"` when selected).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum RuneLook {
    Glowing,
    Known,
    Unknown,
    /// Being changed: red.
    Changing,
}

/// Those made so far.
#[derive(Resource, Default)]
pub(super) struct PanelPictures(HashMap<PanelPicture, Handle<Image>>);

impl PanelPictures {
    pub(super) fn of(
        &mut self,
        picture: PanelPicture,
        images: &mut Assets<Image>,
    ) -> Handle<Image> {
        let made = self.0.entry(picture);
        made.or_insert_with(|| images.add(draw(picture))).clone()
    }
}

/// What the markup shows until it is painted, and the dot between runes.
pub(super) fn name_blanks(mut pictures: ResMut<Pictures>, mut images: ResMut<Assets<Image>>) {
    let clear = image(UVec2::ONE, |_| [0; 4]);
    pictures.name("astrolabe/blank", images.add(clear));
    let dot = SEPARATOR_STROKES.iter().map(|&[x0, y0, x1, y1]| {
        let at = |x: u8, y: u8| grid_place(Vec2::new(f32::from(x), f32::from(y)), DOT);
        (at(x0, y0), at(x1, y1), RUNE_HALF)
    });
    let dot = lines(DOT, &dot.collect::<Vec<_>>(), GOLD, true, None);
    pictures.name("astrolabe/dot", images.add(dot));
}

/// Pixels of a picture to one of the panel's, so it is sharp at twice the size.
const FINE: f32 = 2.0;
/// The buttons' sizes (`markup.rs`), and the dot's.
const RUNE: Vec2 = Vec2::new(32.0, 48.0);
const PALM: Vec2 = Vec2::new(44.0, 56.0);
const DOT: Vec2 = Vec2::new(8.0, 48.0);
/// A step of the runes' grid, half their lines' width and the black round it.
const STEP: f32 = 4.6;
const RUNE_HALF: f32 = 1.6;
const EDGE: f32 = 1.4;
/// How far a glow reaches past the black.
const GLOW: f32 = 7.0;
const GOLD_GLOW: Rgb = [255, 176, 32];
const RED: Rgb = [232, 52, 36];
const RED_GLOW: Rgb = [255, 24, 0];
/// How long a hand is.
const HAND_LENGTH: f32 = 48.0;

/// A line with round ends: from, to, and half its width.
type Line = (Vec2, Vec2, f32);

fn draw(picture: PanelPicture) -> Image {
    match picture {
        PanelPicture::Name(code) => rune_picture(code, INK),
        PanelPicture::Hand { left } => {
            let side = if left { -1.0 } else { 1.0 };
            let heel = Vec2::new(PALM.x / 2.0 + 2.0 * side, PALM.y - 4.0);
            let place = |[x, y]: [f32; 2]| heel + Vec2::new(x * side, -y) * HAND_LENGTH;
            let hand = HAND.map(|(from, to, half)| (place(from), place(to), half * HAND_LENGTH));
            lines(PALM, &hand, GOLD, true, None)
        }
        PanelPicture::Empty => {
            let line = |from: f32, to: f32| {
                let y = RUNE.y / 2.0 + STEP * 2.0;
                (Vec2::new(from, y), Vec2::new(to, y), RUNE_HALF)
            };
            lines(RUNE, &[line(10.0, RUNE.x - 10.0)], STONE, false, None)
        }
        PanelPicture::Rune(rune, look) => {
            let strokes = RUNE_STROKES[usize::from(rune & 31)].iter();
            let strokes: Vec<Line> = strokes
                .map(|&[x0, y0, x1, y1]| {
                    let at = |x: u8, y: u8| grid_place(Vec2::new(f32::from(x), f32::from(y)), RUNE);
                    (at(x0, y0), at(x1, y1), RUNE_HALF)
                })
                .collect();
            let (inside, solid, glow) = match look {
                RuneLook::Glowing => (GOLD, true, Some(GOLD_GLOW)),
                RuneLook::Known => (GOLD, true, None),
                RuneLook::Unknown => (STONE, false, None),
                RuneLook::Changing => (RED, true, Some(RED_GLOW)),
            };
            lines(RUNE, &strokes, inside, solid, glow)
        }
    }
}

/// Where a place on the runes' grid is, the grid in the middle of `size`.
fn grid_place(at: Vec2, size: Vec2) -> Vec2 {
    let grid = Vec2::new(f32::from(GLYPH_WIDTH), f32::from(GLYPH_HEIGHT));
    size / 2.0 + (at - grid / 2.0) * STEP
}

/// Lines filled with `inside` between black edges (thin grey ones, unless
/// `solid`), in a glow if they have one.
fn lines(size: Vec2, lines: &[Line], inside: Rgb, solid: bool, glow: Option<Rgb>) -> Image {
    let (black, edge) = if solid { (0.0, EDGE) } else { (0.35, 0.8) };
    image((size * FINE).as_uvec2(), |pixel| {
        let at = (pixel.as_vec2() + 0.5) / FINE;
        let away = lines.iter().map(|line| outside(at, *line));
        let away = away.fold(f32::INFINITY, f32::min);
        let cover = |to: f32| ((to - away) * FINE + 0.5).clamp(0.0, 1.0);
        let (fill, line) = (cover(0.0), cover(edge));
        let past = ((away - edge) / GLOW).clamp(0.0, 1.0);
        let shine = if glow.is_some() {
            (1.0 - past).powi(2) * 0.85
        } else {
            0.0
        };
        let halo = glow.unwrap_or_default();
        let colour = |i: usize| {
            let over = |under: f32, over: f32, share: f32| under + (over - under) * share;
            let edged = over(f32::from(halo[i]), black * 255.0, line);
            over(edged, f32::from(inside[i]), fill) as u8
        };
        let alpha = line.max(shine) * 255.0;
        [colour(0), colour(1), colour(2), alpha as u8]
    })
}

/// How far outside a line a point is; less than nothing in it.
fn outside(at: Vec2, (from, to, half): Line) -> f32 {
    let along = to - from;
    let share = (at - from).dot(along) / along.length_squared().max(1e-6);
    at.distance(from + along * share.clamp(0.0, 1.0)) - half
}

fn image(size: UVec2, colour: impl Fn(UVec2) -> [u8; 4]) -> Image {
    let places = (0..size.y).flat_map(|y| (0..size.x).map(move |x| UVec2::new(x, y)));
    Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        places.flat_map(colour).collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}
