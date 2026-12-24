//! A scorpion's tail: five beads of shell, each fatter towards its end, up over the back,
//! then the bulb of its sting and the barb curving down from it. It keeps to its bones.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::tail::tail_path;
use super::plates::{on_curve, tube};
use super::{Made, Paint};

const BEADS: usize = 5;
/// How many points its line is told by, for its weights.
const POINTS: usize = 24;

/// The line it runs along, with how thick it is there.
fn line(layout: &Layout) -> Option<impl Fn(f32) -> (Vec3, f32)> {
    let long = layout.parts.tail as f32;
    let path = (long > 0.0 && layout.parts.sting).then(|| tail_path(layout, long))?;
    let (places, sizes) = (path.map(|(at, _)| at), path.map(|(_, thick)| thick));
    Some(move |share: f32| {
        let along = share.clamp(0.0, 1.0) * 3.0;
        let from = (along as usize).min(2);
        let thick = sizes[from] + (sizes[from + 1] - sizes[from]) * (along - from as f32);
        (on_curve(&places, share), thick)
    })
}

/// The points it runs through, from its root to where its sting begins.
pub(in crate::item_art) fn tail_line(layout: &Layout) -> Vec<Vec3> {
    let Some(line) = line(layout) else {
        return Vec::new();
    };
    (0..=POINTS)
        .map(|at| line(at as f32 / POINTS as f32).0)
        .collect()
}

pub(super) fn build(made: &mut Made, layout: &Layout) {
    let Some(line) = line(layout) else {
        return;
    };
    for bead in 0..BEADS {
        let on = |share: f32, size: f32| {
            let (at, thick) = line((bead as f32 + share) / BEADS as f32);
            (at, thick * size * 0.92, thick * size)
        };
        made.limbs.add_shaped(tube(
            &[
                on(-0.05, 0.45),
                on(0.08, 0.8),
                on(0.4, 0.98),
                on(0.78, 1.12),
                on(0.95, 0.95),
                on(1.04, 0.5),
            ],
            Vec3::Z,
            8,
        ));
    }
    let ((end, thick), (before, _)) = (line(1.0), line(0.93));
    let on = (end - before).normalize_or(Vec3::Z);
    // Hanging from the tip: on the way it was going, then down and forwards.
    let at = |along: f32, down: f32| end + (on * along + Vec3::NEG_Y * down) * thick;
    made.limbs.add_shaped(tube(
        &[
            (at(-0.1, 0.0), thick * 0.4, thick * 0.4),
            (at(0.35, 0.05), thick * 0.95, thick * 0.95),
            (at(1.1, 0.25), thick * 1.2, thick * 1.2),
            (at(1.8, 0.65), thick * 0.85, thick * 0.85),
            (at(2.2, 1.05), thick * 0.4, thick * 0.4),
        ],
        Vec3::X,
        8,
    ));
    let barb = tube(
        &[
            (at(2.0, 0.85), thick * 0.45, thick * 0.45),
            (at(2.5, 1.45), thick * 0.3, thick * 0.3),
            (at(2.62, 2.2), thick * 0.16, thick * 0.16),
            (at(2.4, 2.8), thick * 0.02, thick * 0.02),
        ],
        Vec3::X,
        5,
    );
    made.paint(barb, Paint::Towards([150, 52, 28], 0.65));
}
