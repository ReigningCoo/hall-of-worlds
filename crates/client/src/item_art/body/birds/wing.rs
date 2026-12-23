//! A bird's wings, folded: each one sheet of feathers from the wing's front edge to their
//! tips, coverts in rows over the flight feathers, the longest past the rump. Every
//! point moves with the bone or feathers it is on, so the same sheet opens in flight:
//! what is between the arm and the forearm becomes the front of the open wing, and the
//! feathers fan out from the elbow, the wrist and the hand.

use bevy::prelude::*;
use shared::body::{Layout, Side};

use super::super::Shaped;
use super::super::shaped::WingShare;
use super::folded::{ELBOW, Flank, HAND, SHOULDER, TIP, WRIST};
use super::sheet::{Point, Sheet};
use crate::common::rig::WingBone::{self, Arm, Forearm, Hand, Inner, Outer};

/// Feathers on the upper arm, the forearm and the hand.
const ON_ARM: usize = 2;
const ON_FOREARM: usize = 4;
const ON_HAND: usize = 6;
const ALL: usize = ON_ARM + ON_FOREARM + ON_HAND;

/// Rows of points from the front edge to the tips, on a shaft and between two feathers,
/// and how light the feathers are behind each.
const ROWS: [(f32, f32, u8); 6] = [
    (0.0, 0.0, 241),
    (0.2, 0.15, 232),
    (0.38, 0.32, 218),
    (0.62, 0.55, 188),
    (0.85, 0.83, 158),
    (1.0, 0.95, 0),
];
/// Those its underside has.
const UNDER: [usize; 3] = [0, 3, 5];

/// How thick a wing is, in the chest's half width.
const THICK: f32 = 0.05;

pub(super) fn build(feathers: &mut Shaped, layout: &Layout) {
    let flank = Flank::of(layout);
    let left: Vec<Vec<Point>> = (0..=ALL * 2)
        .map(|half| {
            let column = Column::at(half as f32 / 2.0);
            let shaft = half % 2 == 1;
            (ROWS.iter())
                .map(|(on, between, _)| column.point(&flank, if shaft { *on } else { *between }))
                .collect()
        })
        .collect();
    for side in Side::BOTH {
        let mirrored = |point: &Point| {
            let over = |at: Vec3| at.with_x(at.x * side.sign() as f32);
            Point {
                at: over(point.at),
                out: over(point.out),
                share: point.share.map(|share| WingShare { side, ..share }),
            }
        };
        let columns = (left.iter()).map(|column| column.iter().map(mirrored).collect());
        Sheet(columns.collect()).add(feathers, flank.half.x * THICK, &UNDER, |column, row| {
            // Long feathers darker than those by the body.
            let deep = if column / 2 < ON_ARM + 2 { 0.45 } else { 1.0 };
            255 - (f32::from(255 - ROWS[row].2) * deep) as u8 - [0, 14][column / 2 % 2]
        });
    }
}

/// A line along the feathers, from the wing's front edge past the bone they grow from
/// to their tips.
struct Column {
    /// How far off the body it is, in the chest's half width: the first in its skin, so
    /// no gap shows between it and the wing.
    sunk: f32,
    front: Vec2,
    root: Vec2,
    tip: Vec2,
    /// What moves it before its root and behind it, the second of each by a share.
    before: (WingBone, WingBone, f32),
    behind: (Option<WingBone>, WingBone, f32),
}

impl Column {
    /// The one after this many feathers from the body.
    fn at(feather: f32) -> Self {
        let inner = (ON_ARM + ON_FOREARM) as f32;
        // From the shoulder to the wrist, along the open wing's front edge.
        let along = (feather / inner).min(1.0);
        let front =
            SHOULDER.lerp(WRIST, along) + Vec2::X * 0.04 * (along * std::f32::consts::PI).sin();
        let tip = Vec2::new(-0.12 + 0.05 * along, 28.0 + 32.0 * along);
        let before = (Arm, Forearm, along);
        if feather < ON_ARM as f32 {
            let on = feather / ON_ARM as f32;
            Column {
                sunk: [-0.18, 0.0][usize::from(feather > 0.0)],
                front,
                root: SHOULDER.lerp(ELBOW, on),
                tip,
                before,
                behind: (None, Inner, on),
            }
        } else if feather < inner {
            let on = (feather - ON_ARM as f32) / ON_FOREARM as f32;
            Column {
                sunk: 0.0,
                front,
                root: ELBOW.lerp(WRIST, on),
                tip,
                before,
                behind: (Some(Inner), Outer, on),
            }
        } else {
            let on = (feather - inner) / ON_HAND as f32;
            let root = WRIST.lerp(HAND, on);
            Column {
                sunk: 0.0,
                front: root,
                root,
                tip: tip.lerp(TIP, on.powf(0.8)),
                before: (Hand, Hand, 0.0),
                behind: (Some(Outer), Hand, on),
            }
        }
    }

    /// The point this share of the way from the front edge to the tip.
    fn point(&self, flank: &Flank, share: f32) -> Point {
        let along = self.front.x + (self.tip.x - self.front.x) * share;
        let (round, moved) = if along > self.root.x {
            let on = (self.front.x - along) / (self.front.x - self.root.x).max(0.001);
            let (from, to, by) = self.before;
            // On the bone, it moves with that bone alone.
            let bone = f32::from(u8::from(self.behind.0.is_some()));
            let by = by + (bone - by) * on * on;
            (
                self.front.y + (self.root.y - self.front.y) * on,
                (Some(from), to, by),
            )
        } else {
            let on = (self.root.x - along) / (self.root.x - self.tip.x).max(0.001);
            let on = on * on * (3.0 - 2.0 * on);
            (self.root.y + (self.tip.y - self.root.y) * on, self.behind)
        };
        let (at, out) = flank.on(Vec2::new(along, round), self.sunk * flank.half.x);
        let (from, to, share) = moved;
        Point {
            at,
            out,
            share: Some(WingShare {
                side: Side::Left,
                from,
                to,
                share,
            }),
        }
    }
}
