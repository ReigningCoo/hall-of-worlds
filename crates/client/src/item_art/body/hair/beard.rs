//! Beards: a surface over the jaw from the sideburns and under the nose round under
//! the chin, fuller with a moustache, or hanging down the chest, plaited or forked.

use bevy::prelude::*;
use shared::body::Beard;

use super::lock::lock;
use super::scalp::sheet;
use super::{Skull, Triangle};

/// From one ear round the jaw to the other: how many degrees round from the front each
/// column is (the skin's own, so it lies on them), and how far up the beard's edge is there: under the lower lip, round the
/// corners of the mouth, over the cheek and up to a sideburn.
const EDGE: [(f32, f32); 8] = [
    (0.0, -37.5),
    (6.0, -37.3),
    (13.0, -36.0),
    (21.0, -30.5),
    (31.0, -23.5),
    (43.0, -19.0),
    (60.0, -9.0),
    (80.0, 5.0),
];
/// How far down its rows are from that edge to under the jaw, and how much of its
/// thickness each has.
const ROWS: [(f32, f32); 8] = [
    (0.0, 0.0),
    (0.12, 0.8),
    (0.28, 1.0),
    (0.4, 1.0),
    (0.52, 1.0),
    (0.64, 1.0),
    (0.82, 1.0),
    (1.0, 0.0),
];
/// How far off the skin its edges are: enough that no cheek comes through.
const THIN: f32 = 2.0;
/// Under the jaw, as far down as the head goes.
const LOWEST: f32 = -62.0;

/// This beard on the head.
pub(super) fn beard(triangles: &mut Vec<Triangle>, skull: &Skull, beard: Beard) {
    let grow = match beard {
        Beard::None => return,
        Beard::Short => 5.0,
        Beard::Full => 12.0,
        Beard::Long | Beard::Braided | Beard::Forked => 9.0,
    };
    jaw(triangles, skull, grow);
    moustache(triangles, skull, grow * 0.6);
    match beard {
        Beard::None | Beard::Short => {}
        Beard::Full => hang(triangles, skull, 0.0, 75.0, &FULL),
        Beard::Long => hang(triangles, skull, 0.0, 240.0, &LONG),
        Beard::Braided => hang(triangles, skull, 0.0, 240.0, &BRAIDED),
        Beard::Forked => {
            hang(triangles, skull, 1.0, 230.0, &FORKED);
            hang(triangles, skull, -1.0, 230.0, &FORKED);
        }
    }
}

/// Half the width and half the thickness of what hangs from the chin, evenly down it,
/// in shares of half the head's width.
const FULL: [(f32, f32); 5] = [
    (0.5, 0.4),
    (0.58, 0.42),
    (0.5, 0.36),
    (0.34, 0.26),
    (0.08, 0.08),
];
const LONG: [(f32, f32); 6] = [
    (0.5, 0.4),
    (0.56, 0.36),
    (0.5, 0.28),
    (0.4, 0.22),
    (0.24, 0.16),
    (0.04, 0.05),
];
const BRAIDED: [(f32, f32); 9] = [
    (0.5, 0.4),
    (0.4, 0.3),
    (0.2, 0.18),
    (0.28, 0.24),
    (0.17, 0.15),
    (0.24, 0.2),
    (0.14, 0.12),
    (0.18, 0.16),
    (0.04, 0.04),
];
const FORKED: [(f32, f32); 6] = [
    (0.34, 0.38),
    (0.32, 0.32),
    (0.26, 0.24),
    (0.2, 0.18),
    (0.13, 0.12),
    (0.03, 0.03),
];

/// Over the jaw, from the sideburns and under the lip down under the chin.
fn jaw(triangles: &mut Vec<Triangle>, skull: &Skull, grow: f32) {
    let column = |(turn, edge): (f32, f32)| {
        let on = ROWS.map(|(down, thick)| {
            let off = THIN + (grow - THIN) * thick;
            skull.on_face(turn, edge + (LOWEST - edge) * down, off)
        });
        Some(on.to_vec())
    };
    let right = (EDGE.iter().rev()).map(|&(turn, edge)| (-turn, edge));
    let columns: Vec<_> = right.chain(EDGE.into_iter().skip(1)).map(column).collect();
    sheet(triangles, &columns, false);
}

/// Across the upper lip and down round the corners of the mouth.
fn moustache(triangles: &mut Vec<Triangle>, skull: &Skull, thick: f32) {
    // Its top and its bottom edge.
    const HALF: [(f32, f32, f32); 5] = [
        (0.0, -23.5, -28.0),
        (7.0, -23.0, -29.5),
        (14.0, -24.0, -30.8),
        (20.0, -26.0, -33.5),
        (24.0, -29.0, -35.0),
    ];
    let column = |(turn, top, bottom): (f32, f32, f32)| {
        let rows = [(0.0, 0.0), (0.4, 1.0), (0.8, 0.9), (1.0, 0.3)];
        let on = rows.map(|(down, share)| {
            let off = THIN + (thick - THIN) * share;
            skull.on_face(turn, top + (bottom - top) * down, off)
        });
        Some(on.to_vec())
    };
    let right = (HALF.iter().rev()).map(|&(turn, top, bottom)| (-turn, top, bottom));
    let columns: Vec<_> = right.chain(HALF.into_iter().skip(1)).map(column).collect();
    sheet(triangles, &columns, false);
}

/// Hanging from the chin, `long` down the chest and just in front of it, by these
/// widths; `side` parts a forked beard's points to either side.
fn hang<const N: usize>(
    triangles: &mut Vec<Triangle>,
    skull: &Skull,
    side: f32,
    long: f32,
    widths: &[(f32, f32); N],
) {
    /// Room for what is worn on the chest.
    const CLEAR: f32 = 12.0;
    let chest = skull.neck_base.z + skull.chest_front + CLEAR;
    // From inside the hair on the chin.
    let from = skull.on_face(0.0, -44.0, -skull.across * 0.28);
    let broad = (skull.face.as_ref()).map_or(1.0, |face| face.features.beard);
    let path: Vec<(Vec3, f32, f32)> = (widths.iter().enumerate())
        .map(|(at, (wide, thick))| {
            let down = at as f32 / (N - 1) as f32;
            let thick = skull.across * thick;
            // Only what reaches the chest has to come forward for it.
            let reach = (down * long / 160.0).min(1.0);
            let z = from.z + (chest + thick - from.z).max(0.0) * reach * reach;
            let x = side * skull.across * (0.2 + 0.4 * down);
            (
                Vec3::new(x, from.y - long * down, z),
                skull.across * wide * broad,
                thick,
            )
        })
        .collect();
    lock(triangles, &path);
}
