//! A reindeer's ruff (`shared::body::Coat::Ruff`): long hair hanging from the underside
//! of its neck to a ragged edge, longest low down by the breast. Drawn with the skin, so that
//! markings fall on it.

use bevy::prelude::*;
use shared::body::{Coat, Layout};

use super::Triangle;
use super::head::neck_rings;

/// Steps along the neck.
const STEPS: usize = 16;
/// How far up the neck it reaches, and where it is longest.
const TOP: f32 = 0.86;
const LONGEST: f32 = 0.22;
/// The hair across the neck, from one side to the other: how far round from its
/// underside it hangs from, in radians, and how long, in shares of the longest.
const FALLS: [(f32, f32); 7] = [
    (-1.15, 0.0),
    (-0.8, 0.32),
    (-0.42, 0.72),
    (0.0, 1.0),
    (0.42, 0.72),
    (0.8, 0.32),
    (1.15, 0.0),
];

pub(super) fn build(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let hang = layout.parts.coat_length as f32;
    if layout.parts.coat_shape != Coat::Ruff || hang <= 0.0 || layout.head.length <= 0 {
        return;
    }
    let rings = neck_rings(layout);
    // The neck's middle, width and underside a share of the way up it.
    let on = |t: f32| {
        let (from, to, t) = match t < 0.4 {
            true => (rings[0], rings[1], t / 0.4),
            false => (rings[1], rings[2], (t - 0.4) / 0.6),
        };
        (
            from.0.lerp(to.0, t),
            from.1.lerp(to.1, t),
            from.2.lerp(to.2, t),
        )
    };
    let rows: Vec<Vec<Vec3>> = (0..=STEPS)
        .map(|step| {
            let t = step as f32 / STEPS as f32 * TOP;
            let (middle, across, under) = on(t);
            // Swelling from the breast, then thinning out to the throat.
            let long = match t < LONGEST {
                true => (t / LONGEST).sqrt(),
                false => 1.0 - ((t - LONGEST) / (TOP - LONGEST)).powf(1.3),
            };
            // Locks of two lengths in turn, for a ragged edge.
            let lock = if step % 2 == 0 { 1.0 } else { 0.76 };
            (FALLS.iter())
                .map(|(round, share)| {
                    let out = across * round.sin() + under * round.cos();
                    let down = (out.normalize_or(Vec3::NEG_Y) * 0.6 + Vec3::NEG_Y).normalize();
                    // From just inside the skin.
                    middle + out * 0.96 + down * hang * long * lock * share
                })
                .collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for at in 0..FALLS.len() - 1 {
            let [a, b] = [pair[0][at], pair[0][at + 1]];
            let [c, d] = [pair[1][at], pair[1][at + 1]];
            triangles.extend([[a, b, d], [a, d, c]]);
        }
    }
}
