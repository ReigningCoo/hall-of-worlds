//! A gate's frame: its mouldings (`moulding`) carried up the left jamb, over
//! the arch and down the right one, on stepped plinths and with caps where
//! the arch springs (`steps`).

use bevy::prelude::*;
use shared::hall::GateDesign;

use super::detail::Detail;
use super::moulding::{FRAME, PROUD, rails, ways_round};
use super::outline::outline;
use super::profile::{HALF_OPENING, SPRING, jamb};
use super::{GateModel, STONE, steps};

/// Two pieces of a rail meeting at less than this (its cosine) are one curve,
/// shaded smoothly.
const SMOOTH: f32 = 0.88;
/// Two rails nearer than this, in cells, have met.
const NOTHING: f32 = 1e-4;

/// How far the frame reaches each way across, and how high.
pub(super) fn size(design: GateDesign) -> (f32, f32) {
    let arch = outline(design, FRAME);
    let rise = arch.iter().map(|p| p.y).fold(0.0, f32::max);
    (HALF_OPENING + FRAME + steps::REACH, SPRING + rise)
}

pub(super) fn build(model: &mut GateModel, design: GateDesign, detail: Detail) {
    mouldings(model, design, detail);
    let (inner, outer) = (jamb(design), HALF_OPENING + FRAME);
    for side in [-1.0, 1.0] {
        let middle = side * (inner + outer) / 2.0;
        let half = Vec2::new((outer - inner) / 2.0, PROUD);
        steps::build(model, middle, half, steps::plinth(detail));
        steps::build(model, middle, half, steps::cap(detail));
    }
}

/// The mouldings alone, a closed ring round the opening open at the ground.
pub(super) fn mouldings(model: &mut GateModel, design: GateDesign, detail: Detail) {
    let (rails, ways) = (rails(detail), ways_round(design, detail));
    // Each rail from the ground by the left jamb to the ground by the right.
    let paths: Vec<Vec<Vec3>> = rails
        .iter()
        .map(|rail| {
            let over = rail.over(design, &ways);
            let (left, right) = (over[0].x, over[over.len() - 1].x);
            let ground = |x: f32| Vec3::new(x, 0.0, rail.z);
            let mut path = vec![ground(left)];
            path.extend(over.iter().map(|p| Vec3::new(p.x, p.y + SPRING, rail.z)));
            path.push(ground(right));
            path
        })
        .collect();
    for (i, rail) in rails.iter().enumerate() {
        let (path, next) = (&paths[i], &paths[(i + 1) % paths.len()]);
        for piece in 0..path.len() - 1 {
            let on_jamb = piece == 0 || piece == path.len() - 2;
            let colour = if on_jamb { STONE } else { rail.colour };
            strip(model, path, next, piece, colour);
        }
    }
}

/// One piece of the face between a rail and the next, its light running
/// smoothly on into the pieces either side where they make one curve.
fn strip(model: &mut GateModel, path: &[Vec3], next: &[Vec3], piece: usize, colour: super::Rgb) {
    let corners = [path[piece], path[piece + 1], next[piece + 1], next[piece]];
    let along = |piece: usize| {
        let way = |path: &[Vec3]| path[piece + 1] - path[piece];
        (way(path) + way(next)).normalize_or_zero()
    };
    let own = along(piece);
    // The way the face goes where it meets the piece `beside` it.
    let meeting = |beside: Option<usize>| match beside.map(along) {
        Some(other) if other.dot(own) > SMOOTH => (own + other).normalize_or_zero(),
        _ => own,
    };
    let from = meeting(piece.checked_sub(1));
    let to = meeting((piece + 2 < path.len()).then_some(piece + 1));
    // One end may come to nothing (`NOTHING`), as where a roll meets a bead,
    // and has no way of its own to face.
    let normal = |along: Vec3, at: usize| {
        let across = along.cross(next[at] - path[at]);
        if across.length() < NOTHING {
            Vec3::ZERO
        } else {
            across.normalize()
        }
    };
    let (from, to) = (normal(from, piece), normal(to, piece + 1));
    let either = |one: Vec3, other: Vec3| if one == Vec3::ZERO { other } else { one };
    let (from, to) = (either(from, to), either(to, from));
    let normals = [from, to, to, from];
    // The outside, and the inside of the opening, go right through.
    let through = path[piece].z * next[piece].z < 0.0;
    let stone = if through {
        super::unrolled(corners, (from + to).xy().normalize_or_zero())
    } else {
        corners.map(super::in_stone)
    };
    model.smooth_quad(corners, normals, stone, colour);
}
