//! The hair over the scalp: a surface a little off the head, from the crown (or a
//! helmet's rim) down to the hairline, or to the shoulders for long hair.

use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::*;
use shared::body::HairStyle;

use super::{Cover, Skull, Triangle};

/// Columns round the head, and rows down each.
const COLUMNS: usize = 28;
const ROWS: usize = 8;
/// How far hair stands off the scalp: less than a helmet's own gap, so it stays inside.
pub(super) const GROW: f32 = 6.0;
/// Long hair, a little fuller.
const LONG_GROW: f32 = 9.0;

/// The hairline from the middle of the forehead round to the nape: how many degrees
/// round, and how far up the face's rows it is. Over the temple, down in front of the
/// ear, over the ear and down behind it.
const HAIRLINE: [(f32, f32); 17] = [
    (0.0, 38.0),
    (16.0, 37.0),
    (32.0, 34.0),
    (46.0, 28.0),
    (58.0, 19.0),
    (66.0, 6.0),
    (74.0, -4.0),
    (80.0, 2.0),
    (88.0, 14.0),
    (100.0, 12.0),
    (112.0, -8.0),
    (122.0, -25.0),
    (133.0, -38.0),
    (144.0, -46.0),
    (156.0, -50.0),
    (168.0, -52.0),
    (180.0, -53.0),
];
/// How far off the scalp hair is at its edge, where it grows out of the skin.
const THIN: f32 = 1.4;

/// How high the hairline is at this angle.
pub(super) fn hairline(skull: &Skull, turn: f32) -> f32 {
    let round = turn.sin().atan2(turn.cos()).to_degrees().abs();
    let next = HAIRLINE.iter().position(|(at, _)| *at >= round);
    let next = next.unwrap_or(HAIRLINE.len() - 1).max(1);
    let (from, to) = (HAIRLINE[next - 1], HAIRLINE[next]);
    let rise = from.1 + (to.1 - from.1) * (round - from.0) / (to.0 - from.0);
    skull.on_face(round, rise + higher(skull, round), 0.0).y
}

/// How much higher than a plain head's its hair begins here.
fn higher(skull: &Skull, round: f32) -> f32 {
    let Some(face) = &skull.face else {
        return 0.0;
    };
    let [front, temple] = face.features.hairline;
    let near = |middle: f32, wide: f32| (-((round - middle) / wide).powi(2)).exp();
    front * near(0.0, 22.0) + temple * near(42.0, 18.0)
}

/// Close hair: over the scalp to the hairline, thinning into the skin there.
fn close(triangles: &mut Vec<Triangle>, skull: &Skull, cover: &Cover) {
    let crown = skull.middle + Vec3::Y * (skull.up + GROW);
    let column = |(turn, edge): (f32, f32)| {
        let edge = edge + higher(skull, turn.abs());
        let top = match cover.rim {
            Some(_) => {
                let rim = cover.rim_at(turn.to_radians());
                skull.rise_of(turn, rim)
            }
            None => 90.0,
        };
        (top > edge + if cover.rim.is_some() { 12.0 } else { 0.0 }).then(|| {
            (0..=ROWS)
                .map(|row| {
                    let down = row as f32 / ROWS as f32;
                    let rise = top + (edge - top) * down;
                    if rise > 80.0 {
                        return crown;
                    }
                    // Full but for its last row.
                    let off = if row == ROWS { THIN } else { GROW };
                    skull.on_face(turn, rise, off)
                })
                .collect()
        })
    };
    let left = HAIRLINE.into_iter().map(column);
    let right = (HAIRLINE[1..HAIRLINE.len() - 1].iter().rev()).map(|&(turn, edge)| (-turn, edge));
    let columns: Vec<_> = left.chain(right.map(column)).collect();
    sheet(triangles, &columns, true);
}

/// The hair on the head, as this style wears it: short, long, or pulled back close to
/// the head for a tail, braids or a knot.
pub(super) fn cap(triangles: &mut Vec<Triangle>, skull: &Skull, cover: &Cover, style: HairStyle) {
    if style != HairStyle::Long {
        return close(triangles, skull, cover);
    }
    let grow = if cover.pressed { GROW } else { LONG_GROW };
    // Shoulder length: a little above where the neck meets them.
    let shoulders = skull.neck_base.y + 30.0;
    let columns: Vec<Option<Vec<Vec3>>> = (0..COLUMNS)
        .map(|column| {
            let turn = column as f32 / COLUMNS as f32 * TAU;
            let mut bottom = skull.down_to(hairline(skull, turn), grow);
            // Framing the face, then down to the shoulders at the sides and back.
            let off_face = ((turn.sin().abs().asin() - FRAC_PI_4) / 0.6).clamp(0.0, 1.0);
            let off_face = if turn.cos() < 0.0 { 1.0 } else { off_face };
            let hanging = skull.down_to(shoulders, grow);
            bottom += (hanging - bottom) * off_face;
            let top = match cover.rim {
                Some(_) => skull.down_to(cover.rim_at(turn), grow),
                None => 0.0,
            };
            (top + 0.02 < bottom).then(|| {
                (0..=ROWS)
                    .map(|row| {
                        let down = top + (bottom - top) * row as f32 / ROWS as f32;
                        skull.at(turn, down, grow)
                    })
                    .collect()
            })
        })
        .collect();
    sheet(triangles, &columns, true);
}

/// Both faces of a surface through columns of points, each as long as the others,
/// skipping any pair with a column missing; `round` joins the last to the first.
pub(super) fn sheet(triangles: &mut Vec<Triangle>, columns: &[Option<Vec<Vec3>>], round: bool) {
    let pairs = if round {
        columns.len()
    } else {
        columns.len() - 1
    };
    for at in 0..pairs {
        let (Some(a), Some(b)) = (&columns[at], &columns[(at + 1) % columns.len()]) else {
            continue;
        };
        for row in 0..a.len().min(b.len()) - 1 {
            for [p, q, r] in [
                [a[row], b[row], b[row + 1]],
                [a[row], b[row + 1], a[row + 1]],
            ] {
                // Nothing where the rows meet at the crown.
                if (q - p).cross(r - p).length() < 1.0 {
                    continue;
                }
                triangles.push([p, q, r]);
                triangles.push([p, r, q]);
            }
        }
    }
}
