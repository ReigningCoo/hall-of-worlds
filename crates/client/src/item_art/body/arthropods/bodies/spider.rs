//! A spider: one front body with its face at the front of it, eight eyes and two stout
//! fangs, on a stalk of a waist a great round abdomen with a pattern down its back and
//! spinnerets at its end.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::plates::{Fine, Outline, tube};
use super::super::{Made, Paint, Sizes, jaws};

/// Its front body as far as its face, along its front.
const FRONT: [[f32; 5]; 8] = [
    [0.0, 0.34, 0.34, 0.3, 0.0],
    [0.07, 0.72, 0.62, 0.56, 0.0],
    [0.3, 1.02, 0.86, 0.78, 0.0],
    [0.58, 1.0, 0.94, 0.8, 0.0],
    [0.82, 0.78, 0.96, 0.78, 0.04],
    [1.06, 0.68, 0.98, 0.74, 0.08],
    [1.26, 0.58, 0.8, 0.6, 0.06],
    [1.36, 0.36, 0.46, 0.36, 0.04],
];
/// Under a person's body, as full as what it carries stands on.
const TAURS: [[f32; 5]; 6] = [
    [-0.02, 0.34, 0.34, 0.3, 0.0],
    [0.07, 0.82, 0.8, 0.74, 0.0],
    [0.3, 1.04, 1.02, 0.98, 0.0],
    [0.66, 0.96, 1.03, 0.98, 0.0],
    [0.96, 0.72, 0.9, 0.86, 0.0],
    [1.12, 0.4, 0.46, 0.46, 0.0],
];
const WAIST: [[f32; 5]; 3] = [
    [-0.2, 0.22, 0.24, 0.2, 0.1],
    [-0.04, 0.2, 0.22, 0.18, 0.06],
    [0.14, 0.24, 0.24, 0.22, 0.02],
];
/// Its abdomen, in shares of its length, highest towards its front.
const ABDOMEN: [[f32; 5]; 8] = [
    [-1.01, 0.05, 0.05, 0.05, 0.0],
    [-0.97, 0.46, 0.46, 0.4, 0.04],
    [-0.82, 0.94, 0.98, 0.82, 0.12],
    [-0.55, 1.18, 1.3, 1.0, 0.2],
    [-0.34, 1.26, 1.46, 1.02, 0.24],
    [-0.16, 0.98, 1.16, 0.8, 0.22],
    [-0.07, 0.52, 0.6, 0.44, 0.2],
    [-0.04, 0.05, 0.05, 0.05, 0.2],
];
/// How far along the abdomen each pale bar down its back is, and how wide.
const BARS: [[f32; 2]; 4] = [[-0.36, 0.105], [-0.51, 0.09], [-0.65, 0.07], [-0.77, 0.05]];

pub(super) fn build(layout: &Layout, sizes: &Sizes) -> Made {
    let mut made = Made::default();
    let body = Vec3::new(sizes.across, sizes.deep, sizes.front);
    let part = |rows: &[[f32; 5]]| Outline::new(rows, sizes.base, body);
    // One with a head of its own, as it changes into another, has its face there.
    let front = if layout.upper.is_some() {
        part(&TAURS)
    } else {
        part(&FRONT)
    };
    made.trunk.add_shaped(front.whole(Fine(11, 16)));
    if sizes.rear > 0.0 {
        made.trunk.add_shaped(part(&WAIST).whole(Fine(2, 7)));
        abdomen(&mut made, sizes);
    }
    let Some((middle, half)) = sizes.head else {
        return made;
    };
    face(&mut made, layout, &front, middle, half);
    made
}

fn abdomen(made: &mut Made, sizes: &Sizes) {
    let size = Vec3::new(sizes.across, sizes.deep, sizes.rear);
    let abdomen = Outline::new(&ABDOMEN, sizes.base, size);
    made.trunk.add_shaped(abdomen.whole(Fine(12, 18)));
    let surface = abdomen.surface();
    let mut bars = Vec::new();
    for [along, wide] in BARS {
        // From the middle of its back out and forwards: a row of arrows.
        let bar: Vec<Vec2> = (0..=4)
            .map(|at| {
                let share = at as f32 / 4.0;
                Vec2::new(along - share * 0.055, 0.25 - share * wide)
            })
            .collect();
        bars.extend(surface.strip(&bar, |share| size.z * 0.024 * (1.0 - share * 0.8), 3.0));
    }
    made.paint_both(bars, Paint::Towards([206, 186, 150], 0.5));
    let end = sizes.base + Vec3::new(0.0, -0.12 * size.y, -0.96 * size.z);
    for (out, down, long) in [(0.13, 0.0, 0.13), (0.07, 0.12, 0.09)] {
        let on = |share: f32, thick: f32| {
            let at = end + Vec3::new(out * size.x, -down * size.y, -share * long * size.z);
            (at, size.x * thick, size.x * thick)
        };
        (made.limbs).add_both(tube(
            &[on(-0.6, 0.06), on(0.3, 0.075), on(1.0, 0.03)],
            Vec3::Y,
            6,
        ));
    }
}

/// Its eyes in two rows, its fangs, and the short feelers beside them.
fn face(made: &mut Made, layout: &Layout, front: &Outline, middle: Vec3, half: Vec3) {
    let surface = front.surface();
    let bead = |along: f32, turn: f32, size: f32| {
        let (at, out) = surface.on(Vec2::new(along, turn));
        (at, (out + Vec3::Z * 0.35).normalize(), half.x * size)
    };
    jaws::beads(
        made,
        &[
            bead(1.265, 0.215, 0.2),
            bead(1.24, 0.135, 0.13),
            bead(1.13, 0.2, 0.13),
            bead(1.12, 0.12, 0.12),
        ],
    );
    let on = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z) * half;
    let fang = layout.parts.fangs as f32;
    if fang > 0.0 {
        jaws::fangs(made, on(0.27, -0.2, 0.72), fang, half.x * 0.27);
    }
    let thick = half.x * 0.11;
    let ring = |x: f32, y: f32, z: f32, size: f32| (on(x, y, z), thick * size, thick * size);
    made.limbs.add_both(tube(
        &[
            ring(0.5, -0.45, 0.3, 0.9),
            ring(0.85, 0.1, 0.8, 1.05),
            ring(0.95, 0.35, 1.25, 0.95),
            ring(0.88, 0.0, 1.8, 0.95),
            ring(0.78, -0.75, 2.05, 1.15),
            ring(0.72, -1.2, 2.1, 0.4),
        ],
        Vec3::Y,
        6,
    ));
}
