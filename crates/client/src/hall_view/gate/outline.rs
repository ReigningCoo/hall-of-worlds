//! The frame's own outline round its opening: round, pointed or square by the
//! design's family, `grow` cells outside the opening's widest. The same curve
//! at different distances carries every moulding and the runes' band.

use bevy::prelude::*;
use shared::hall::GateDesign;
use std::f32::consts::PI;

use super::profile::{HALF_OPENING, pointed, top};

/// Pieces a round outline is drawn with.
const STEPS: usize = 24;
/// How much of a square outline's corners is cut off.
const CUT: f32 = 0.05;

/// Whether a design's outline has corners rather than a curve.
pub(super) fn is_square(design: GateDesign) -> bool {
    matches!(design, GateDesign::SquareLintel | GateDesign::SteppedCorbel)
}

/// Whether a design's outline comes to a point, with no room for a rune at it.
pub(super) fn is_pointed(design: GateDesign) -> bool {
    matches!(design, GateDesign::PointedArch | GateDesign::Ogee)
}

/// The outline's points from the top of the left jamb over to the right one's,
/// relative to `(0, SPRING)`.
pub(super) fn outline(design: GateDesign, grow: f32) -> Vec<Vec2> {
    let u = HALF_OPENING + grow;
    let highest = top(design).iter().map(|p| p.y).fold(0.0, f32::max);
    if is_square(design) {
        let y = highest + grow;
        return vec![
            Vec2::new(-u, 0.0),
            Vec2::new(-u, y - CUT),
            Vec2::new(CUT - u, y),
            Vec2::new(u - CUT, y),
            Vec2::new(u, y - CUT),
            Vec2::new(u, 0.0),
        ];
    }
    if is_pointed(design) {
        return pointed(u);
    }
    // Half a circle, on straight sides where the opening is taller than one.
    let base = (highest - HALF_OPENING).max(0.0);
    let mut points = vec![Vec2::new(-u, 0.0)];
    points.extend((0..=STEPS).map(|i| {
        let angle = PI * (1.0 - i as f32 / STEPS as f32);
        Vec2::new(u * angle.cos(), base + u * angle.sin())
    }));
    points.push(Vec2::new(u, 0.0));
    points
}

/// How far round a point is, seen from `(0, SPRING)`: half a turn at the left
/// jamb's top, 0 at the right's.
pub(super) fn angle(p: Vec2) -> f32 {
    let y = if p.y < 1e-5 { 0.0 } else { p.y };
    y.atan2(p.x)
}

/// Where the ray from `(0, SPRING)` at `at` crosses a curve whose points each
/// go further round than the last.
pub(super) fn crossing(curve: &[Vec2], at: f32) -> Vec2 {
    let way = Vec2::from_angle(at);
    for pair in curve.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let apart = way.perp_dot(a - b);
        if at <= angle(a) + 1e-6 && at >= angle(b) - 1e-6 && apart.abs() > 1e-9 {
            return a.lerp(b, (way.perp_dot(a) / apart).clamp(0.0, 1.0));
        }
    }
    if at > PI / 2.0 {
        curve[0]
    } else {
        curve[curve.len() - 1]
    }
}
