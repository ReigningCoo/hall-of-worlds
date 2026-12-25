//! The address along the wedge's front, from the shared rune strokes as on the
//! gates (`shared::hall::RUNE_STROKES`). A rune the player knows is inlaid with
//! gold; one they don't is only cut: a hollow line of bare stone between black
//! edges, so it is told apart by its shape as well as its colour.

use bevy::prelude::*;
use shared::hall::{
    CODE_LENGTH, GLYPH_HEIGHT, GLYPH_WIDTH, GateCode, RUNE_STROKES, SEPARATOR_STROKES, Stroke,
};
use shared::rune::KnownRunes;

use super::shape::{BLACK, GOLD, Rgb, STONE, Shape};
use super::wedge::Front;

/// A step of the runes' grid, and how far up the front their middle is.
const STEP: f32 = 0.046;
const MIDDLE: f32 = 0.22;
/// Between runes, and the separator's width, in grid steps.
const GAP: f32 = 1.4;
const SEPARATOR: f32 = 2.0;
/// The runes come after the first 3, as `GateCode` shows them.
const BEFORE_SEPARATOR: usize = 3;
/// Half a stroke's width in grid steps: its black edge's, gold's, and the bare
/// stone's in a rune that is only cut.
const EDGE: f32 = 0.68;
const INLAID: f32 = 0.4;
const HOLLOW: f32 = 0.34;
/// How far the layers stand off the stone.
const OFF: [f32; 2] = [0.004, 0.008];

pub(super) fn build(code: GateCode, known: KnownRunes) -> Shape {
    let mut shape = Shape::default();
    let rune = f32::from(GLYPH_WIDTH);
    let mut left = -width() / 2.0;
    for (i, &index) in code.0.iter().enumerate() {
        if i == BEFORE_SEPARATOR {
            let middle = left + (SEPARATOR - rune) / 2.0;
            glyph(&mut shape, SEPARATOR_STROKES, middle, true);
            left += SEPARATOR + GAP;
        }
        let strokes = RUNE_STROKES[usize::from(index & 31)];
        glyph(&mut shape, strokes, left, known.knows(index));
        left += rune + GAP;
    }
    shape
}

/// The whole address's width, in grid steps.
fn width() -> f32 {
    CODE_LENGTH as f32 * (f32::from(GLYPH_WIDTH) + GAP) + SEPARATOR
}

/// One rune, its left side `left` grid steps along. Every edge first, so where
/// strokes meet none is drawn across another's middle.
fn glyph(shape: &mut Shape, strokes: &[Stroke], left: f32, known: bool) {
    let (inside, half) = if known {
        (GOLD, INLAID)
    } else {
        (STONE, HOLLOW)
    };
    for (half, colour, off) in [(EDGE, BLACK, OFF[0]), (half, inside, OFF[1])] {
        for &stroke in strokes {
            strip(shape, stroke, left, half, (colour, off));
        }
    }
}

fn strip(
    shape: &mut Shape,
    [x0, y0, x1, y1]: Stroke,
    left: f32,
    half: f32,
    (colour, off): (Rgb, f32),
) {
    let front = Front::new();
    let top = MIDDLE + f32::from(GLYPH_HEIGHT) * STEP / 2.0;
    let point = |x: u8, y: u8| Vec2::new((left + f32::from(x)) * STEP, top - f32::from(y) * STEP);
    let (from, to) = (point(x0, y0), point(x1, y1));
    let along = (to - from).try_normalize().unwrap_or(Vec2::X) * half * STEP;
    let across = along.perp();
    let (from, to) = (from - along, to + along);
    let corners = [from - across, to - across, to + across, from + across];
    shape.face(
        &corners.map(|corner| front.at(corner, off)),
        front.normal,
        colour,
    );
}
