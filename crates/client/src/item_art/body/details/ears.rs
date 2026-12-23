//! Ears as cups: a leaf of skin rolled in at its edges, open to the front or the side,
//! its back in the coat's colour (part of the skin) and its hollow in a darker one.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Ears, HeadShape, Layout, Tail, Toes, Wings};

use super::super::Triangle;
use super::{HeadAxes, crown, on_both, outwards};

/// How an ear stands: where from, as shares of the skull's top and half width; which way
/// it runs, how it bends and which way it opens, across, up and forwards; and how wide
/// it is, as a share of its length.
struct Stand {
    root: (f32, f32),
    way: Vec3,
    bend: Vec3,
    open: Vec3,
    wide: f32,
    /// How wide it is from its root to its tip, in shares.
    outline: [f32; 5],
}

/// Round the back of an ear, from edge to edge: how far across, and how far out.
const BACK: [(f32, f32); 5] = [
    (-1.0, 0.0),
    (-0.72, 0.72),
    (0.0, 1.0),
    (0.72, 0.72),
    (1.0, 0.0),
];

const LEAF: [f32; 5] = [0.62, 1.0, 0.92, 0.58, 0.0];

fn stand(layout: &Layout) -> Stand {
    let v = Vec3::new;
    match layout.parts.ear_shape {
        Ears::Upright => Stand {
            root: (0.72, 0.58),
            way: v(0.22, 1.0, -0.1),
            bend: v(0.0, 0.0, 0.05),
            open: v(0.45, 0.0, 1.0),
            wide: 0.27,
            outline: LEAF,
        },
        // A bat's: great cups, open to the front.
        Ears::Long if layout.parts.wings == Wings::Leather => Stand {
            root: (0.55, 0.62),
            way: v(0.42, 1.0, 0.05),
            bend: v(-0.04, 0.0, 0.04),
            open: v(0.3, 0.0, 1.0),
            wide: 0.33,
            outline: [0.62, 1.0, 0.94, 0.62, 0.08],
        },
        // A donkey's and a mule's: broader than a rabbit's, and spread.
        Ears::Long if layout.parts.toes == Toes::One => Stand {
            root: (0.8, 0.55),
            way: v(0.36, 1.0, -0.2),
            bend: v(-0.05, 0.0, 0.06),
            open: v(0.6, 0.1, 1.0),
            wide: 0.155,
            outline: [0.5, 0.9, 1.0, 0.74, 0.0],
        },
        Ears::Long => Stand {
            root: (0.8, 0.45),
            way: v(0.22, 1.0, -0.22),
            bend: v(-0.02, 0.0, 0.06),
            open: v(0.6, 0.1, 1.0),
            wide: 0.12,
            outline: [0.55, 0.95, 1.0, 0.72, 0.0],
        },
        Ears::Round => Stand {
            root: (0.75, 0.68),
            way: v(0.3, 1.0, -0.15),
            bend: Vec3::ZERO,
            open: v(0.4, 0.0, 1.0),
            wide: 0.55,
            outline: [0.8, 1.05, 1.0, 0.72, 0.3],
        },
        Ears::Sideways => Stand {
            root: (0.5, 0.8),
            way: v(1.0, -0.12, -0.08),
            bend: v(0.0, -0.2, 0.0),
            open: v(-0.05, -0.35, 1.0),
            wide: 0.27,
            outline: [0.5, 0.95, 1.0, 0.68, 0.0],
        },
        Ears::Dropped => Stand {
            root: (0.7, 0.85),
            way: v(0.35, -1.0, 0.1),
            bend: v(-0.12, 0.0, 0.0),
            open: v(-0.3, 0.0, 1.0),
            wide: 0.24,
            outline: [0.7, 1.0, 1.0, 0.7, 0.15],
        },
        Ears::Swept => Stand {
            root: (0.5, 0.85),
            way: v(0.9, 0.35, -0.2),
            bend: Vec3::ZERO,
            open: v(0.2, 0.0, 1.0),
            wide: 0.18,
            outline: LEAF,
        },
    }
}

/// The left ear.
struct Cup {
    /// From its root to its tip: the middle, half its width and how deep it is there.
    rows: Vec<(Vec3, f32, f32)>,
    across: Vec3,
    open: Vec3,
}

impl Cup {
    fn of(layout: &Layout, shape: &HeadShape) -> Option<Self> {
        let bat = layout.parts.wings == Wings::Leather;
        // A bat's are most of its head.
        let reach = layout.parts.ears as f32 * if bat { 1.4 } else { 1.0 };
        if reach <= 0.0 {
            return None;
        }
        let stand = stand(layout);
        let skull = crown(shape);
        let root = HeadAxes::of(layout, shape).at(
            skull.along as f32,
            skull.back as f32 * stand.root.0,
            skull.half as f32 * stand.root.1,
        );
        let way = stand.way.normalize();
        let open = (stand.open - way * stand.open.dot(way)).normalize();
        let rows = (stand.outline.iter().enumerate())
            .map(|(at, wide)| {
                let t = at as f32 / 4.0;
                let half = wide * stand.wide * reach;
                // From a little inside the head.
                let along = way * (t * 1.06 - 0.06) + stand.bend * t * t * 2.0;
                // Rolled nearly shut at the root, flatter to the tip.
                (root + along * reach, half, half * (1.0 - 0.45 * t))
            })
            .collect();
        Some(Cup {
            rows,
            across: way.cross(open),
            open,
        })
    }

    /// A sheet through a line across each row, its points given by how far across and
    /// how far into the cup they are, facing out of the cup's back or `inside` it.
    fn sheet(&self, line: &[(f32, f32)], inside: bool) -> Vec<Triangle> {
        let point = |(at, half, deep): (Vec3, f32, f32), (side, back): (f32, f32)| {
            at + self.across * side * half - self.open * back * deep
        };
        let mut sheet = Vec::new();
        for pair in self.rows.windows(2) {
            for edge in line.windows(2) {
                let [a, b] = [edge[0], edge[1]].map(|at| point(pair[0], at));
                let [c, d] = [edge[0], edge[1]].map(|at| point(pair[1], at));
                let back = self.across * (edge[0].0 + edge[1].0) * 0.8 - self.open;
                let out = if inside { -back } else { back };
                sheet.push(outwards([a, b, d], out));
                // Nothing left of it at a pointed tip.
                if c.distance_squared(d) > 0.01 {
                    sheet.push(outwards([a, d, c], out));
                }
            }
        }
        on_both(sheet)
    }
}

impl Cup {
    /// A round spot on the back of both ears, towards the tip, standing this many times
    /// as far out as the back does.
    fn spot(&self, off: f32) -> Vec<Triangle> {
        const ROUND: usize = 8;
        const AT: f32 = 2.4;
        let on = |side: f32, along: f32| {
            let row = (along.floor() as usize).min(self.rows.len() - 2);
            let share = along - row as f32;
            let [low, high] = [self.rows[row], self.rows[row + 1]];
            let (at, half) = (low.0.lerp(high.0, share), low.1.lerp(high.1, share));
            let deep = low.2.lerp(high.2, share) * (1.0 - side * side * 0.54) * off;
            at + self.across * side * half - self.open * deep
        };
        let rim = |at: usize| {
            let (sin, cos) = (at as f32 / ROUND as f32 * TAU).sin_cos();
            on(cos * 0.42, AT + sin * 0.62)
        };
        on_both(
            (0..ROUND)
                .map(|at| outwards([on(0.0, AT), rim(at), rim(at + 1)], -self.open))
                .collect(),
        )
    }
}

/// The false eyes a tiger and a leopard have behind them: the black backs of their
/// ears, and the pale spots on those.
pub(super) fn false_eyes(layout: &Layout, shape: &HeadShape) -> Option<[Vec<Triangle>; 2]> {
    let cup = Cup::of(layout, shape).filter(|_| layout.parts.tail_shape == Tail::Cat)?;
    let over = BACK.map(|(side, back)| (side * 1.03, back * 1.08));
    Some([cup.sheet(&over, false), cup.spot(1.16)])
}

/// The backs of both ears, for the skin.
pub(in crate::item_art::body) fn outsides(layout: &Layout, shape: &HeadShape) -> Vec<Triangle> {
    Cup::of(layout, shape).map_or_else(Vec::new, |cup| cup.sheet(&BACK, false))
}

/// Their hollows.
pub(super) fn insides(layout: &Layout, shape: &HeadShape) -> Vec<Triangle> {
    const HOLLOW: [(f32, f32); 3] = [(-1.0, 0.0), (0.0, 0.62), (1.0, 0.0)];
    Cup::of(layout, shape).map_or_else(Vec::new, |cup| cup.sheet(&HOLLOW, true))
}
