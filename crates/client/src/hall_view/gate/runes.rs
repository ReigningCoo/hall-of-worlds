//! A gate's code cut round the band over its arch, on both faces, from the
//! shared rune strokes (`shared::hall::RUNE_STROKES`): never a font, so every
//! rune shown anywhere is the same.

use bevy::prelude::*;
use shared::hall::{
    CODE_LENGTH, GLYPH_HEIGHT, GLYPH_WIDTH, GateCode, GateDesign, RUNE_STROKES, SEPARATOR_STROKES,
    Stroke,
};

use super::moulding::{BAND_FACE, BAND_FROM, BAND_TO};
use super::outline::{is_pointed, is_square, outline};
use super::profile::SPRING;
use super::{GateModel, RUNE_GOLD, Rgb};

/// A step of the runes' grid: a rune's height is most of the band's.
const STEP: f32 = 0.0208;
/// Space between runes, straight and round a curve (where their feet draw
/// together), and the separator's width, in grid steps.
const GAP_STEPS: f32 = 1.6;
const CURVED_GAP_STEPS: f32 = 2.7;
const SEPARATOR_STEPS: f32 = 1.6;
/// A stroke's width, in grid steps, and how far it stands off the face.
const STROKE_STEPS: f32 = 0.7;
const STAND_OFF: f32 = 0.006;
/// The black outline round each stroke, in grid steps.
const OUTLINE_STEPS: f32 = 0.35;
const OUTLINE: Rgb = [0, 0, 0];
/// The runes come after the first 3, as `GateCode` shows them.
const BEFORE_SEPARATOR: usize = 3;

/// The code's runes along the band of a gate of `design`.
pub(super) fn build(model: &mut GateModel, design: GateDesign, code: GateCode) {
    let rune = f32::from(GLYPH_WIDTH);
    let gap = if is_square(design) {
        GAP_STEPS
    } else {
        CURVED_GAP_STEPS
    };
    // Each glyph, its width and its middle, in steps from the code's start.
    let mut glyphs: Vec<(f32, &[Stroke])> = Vec::new();
    let (mut x, mut separator) = (0.0, 0.0);
    for (i, &index) in code.0.iter().enumerate() {
        if i == BEFORE_SEPARATOR {
            separator = x + SEPARATOR_STEPS / 2.0;
            glyphs.push((separator, SEPARATOR_STROKES));
            x += SEPARATOR_STEPS + gap;
        }
        glyphs.push((x + rune / 2.0, RUNE_STROKES[usize::from(index & 31)]));
        x += rune + gap;
    }
    debug_assert_eq!(glyphs.len(), CODE_LENGTH + 1);
    // Round a point no rune would be whole: the separator goes there.
    let middle = if is_pointed(design) {
        separator
    } else {
        (x - gap) / 2.0
    };

    let band = Path::along(outline(design, (BAND_FROM + BAND_TO) / 2.0));
    for (at, strokes) in glyphs {
        let (centre, along) = band.at((at - middle) * STEP, rune * STEP / 2.0);
        for &stroke in strokes {
            // On the back the code reads the right way from behind too.
            for side in [1.0, -1.0] {
                inlay(model, stroke, centre, along, side);
            }
        }
    }
}

/// A line of points, measured along from its middle.
struct Path {
    points: Vec<Vec2>,
    half: f32,
}

impl Path {
    fn along(points: Vec<Vec2>) -> Self {
        let length: f32 = points.windows(2).map(|p| p[0].distance(p[1])).sum();
        Self {
            points,
            half: length / 2.0,
        }
    }

    fn point(&self, from_middle: f32) -> Vec2 {
        let mut left = from_middle + self.half;
        for pair in self.points.windows(2) {
            let length = pair[0].distance(pair[1]);
            if left <= length {
                return pair[0].lerp(pair[1], left / length.max(1e-6));
            }
            left -= length;
        }
        self.points[self.points.len() - 1]
    }

    /// The point so far from the middle, and the way the line goes there,
    /// over `reach` either side.
    fn at(&self, from_middle: f32, reach: f32) -> (Vec2, Vec2) {
        let way = self.point(from_middle + reach) - self.point(from_middle - reach);
        (self.point(from_middle), way.normalize_or(Vec2::X))
    }
}

/// One stroke of the glyph whose middle is `centre` as a flat strip just off
/// a face (`side` 1 the front, -1 the back, mirrored).
fn inlay(model: &mut GateModel, stroke: Stroke, centre: Vec2, along: Vec2, side: f32) {
    let [x0, y0, x1, y1] = stroke.map(f32::from);
    let half = Vec2::new(f32::from(GLYPH_WIDTH), f32::from(GLYPH_HEIGHT)) / 2.0;
    let point = |x: f32, y: f32| {
        let p = centre + (along * (x - half.x) + along.perp() * (half.y - y)) * STEP;
        Vec2::new(p.x * side, p.y + SPRING)
    };
    let (from, to) = (point(x0, y0), point(x1, y1));
    let way = (to - from).try_normalize().unwrap_or(Vec2::X);
    let normal = Vec3::Z * side;
    // A black outline just behind the stroke, so it stands out from the stone.
    for (widen, off, colour) in [
        (OUTLINE_STEPS, STAND_OFF / 2.0, OUTLINE),
        (0.0, STAND_OFF, RUNE_GOLD),
    ] {
        let half = (STROKE_STEPS / 2.0 + widen) * STEP;
        let across = way.perp() * half;
        let (a, b) = (from - way * half, to + way * half);
        let z = side * (BAND_FACE + off);
        let corners = [a - across, b - across, b + across, a + across].map(|p| p.extend(z));
        model.quad(corners, normal, colour);
    }
}
