//! The skin of a wing beside four legs: columns of points from the arm to its trailing
//! edge, some down the lines it hangs from (the body's side, its innermost fold, the
//! fingers) and some between, where the edge is drawn in.

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::Side;

use super::super::Shaped;
use super::super::birds::sheet::{Point, Sheet};
use super::super::shaped::WingShare;
use super::fold::{FINGERS, Fold};
use super::tint;
use crate::common::rig::WingBone;

/// Rows of points from the front edge to the hind one, and those underneath.
const ROWS: [f32; 6] = [0.0, 0.16, 0.36, 0.58, 0.8, 1.0];
const UNDER: [usize; 4] = [0, 2, 4, 5];
/// Columns from each line to the next.
const BETWEEN: usize = 4;
/// How far the edge is drawn in between two lines.
const DRAWN_IN: f32 = 0.2;
/// How far the skin hangs in as it is folded, and how thick it is, in the wing's reach.
const SLACK: f32 = 0.012;
const THICK: f32 = 0.0025;

/// How light it is by a line and between two, above, and underneath.
const LIGHT: [u8; 2] = [214, 250];
const BELOW: u8 = 178;

/// A line the skin hangs from: what moves it, and where it runs.
struct Line<'a> {
    bone: Option<WingBone>,
    at: Box<dyn Fn(f32) -> Vec3 + 'a>,
}

fn lines(fold: &Fold) -> Vec<Line<'_>> {
    let mut lines = vec![
        Line {
            bone: None,
            at: Box::new(|share| fold.on_body(share)),
        },
        Line {
            bone: Some(WingBone::Inner),
            at: Box::new(|share| fold.elbow.lerp(fold.inner, share)),
        },
    ];
    // The hindmost finger is the next out.
    lines.extend((0..FINGERS).rev().map(|nth| Line {
        bone: Some(WingBone::Finger(nth as u8)),
        at: Box::new(move |share| fold.wrist.lerp(fold.fingers[nth], share)),
    }));
    lines
}

pub(super) fn build(wings: &mut Shaped, fold: &Fold, colour: [u8; 3]) {
    let lines = lines(fold);
    let mut columns: Vec<Vec<Point>> = Vec::new();
    for (nth, pair) in lines.windows(2).enumerate() {
        for step in 0..BETWEEN {
            let across = step as f32 / BETWEEN as f32;
            columns.push(
                ROWS.map(|row| point(fold, pair, (nth, across), row))
                    .to_vec(),
            );
        }
    }
    let last = &lines[lines.len() - 2..];
    let end = (lines.len() - 2, 1.0);
    columns.push(ROWS.map(|row| point(fold, last, end, row)).to_vec());
    for side in Side::BOTH {
        let from = wings.colours.len();
        let over = |point: &Point| mirrored(point, side);
        let sheet = (columns.iter()).map(|column| column.iter().map(over).collect());
        let shade = |column: usize, _| {
            let by_line = [0, BETWEEN - 1].contains(&(column % BETWEEN));
            LIGHT[usize::from(!by_line)]
        };
        // Folded, some of it lies over the rest: which side is up is told by how its
        // columns and rows go when it is open.
        let wound = (fold.reach * THICK, Some(side == Side::Left));
        Sheet(sheet.collect()).add_wound(wings, wound, (&UNDER, BELOW), shade);
        tint(wings, from, colour);
    }
}

/// The point this far across from one line to the next and this far down them.
fn point(fold: &Fold, pair: &[Line], (nth, across): (usize, f32), row: f32) -> Point {
    let between = (across * PI).sin();
    let along = row * (1.0 - DRAWN_IN * between);
    let slack = Vec3::X * fold.reach * SLACK * between * (row * PI).sin();
    let at = (pair[0].at)(along).lerp((pair[1].at)(along), across) - slack;
    // Its front edge is the arm's, or the forearm's.
    let (from, to, share) = match (nth, row <= 0.0) {
        (0, true) => (Some(WingBone::Arm), WingBone::Arm, 0.0),
        (1, true) => (Some(WingBone::Forearm), WingBone::Forearm, 0.0),
        _ => (
            pair[0].bone,
            pair[1].bone.unwrap_or(WingBone::Inner),
            across,
        ),
    };
    Point {
        at,
        out: Vec3::X,
        share: Some(WingShare {
            side: Side::Left,
            pair: fold.pair,
            from,
            to,
            share,
        }),
    }
}

pub(super) fn mirrored(point: &Point, side: Side) -> Point {
    let over = |at: Vec3| at.with_x(at.x * side.sign() as f32);
    Point {
        at: over(point.at),
        out: over(point.out),
        share: point.share.map(|share| WingShare { side, ..share }),
    }
}
