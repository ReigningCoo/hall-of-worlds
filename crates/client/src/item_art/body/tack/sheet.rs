//! A sheet lying over a body's back: a pad, a blanket, a saddle's skirts or its seat,
//! open where something stands up through it.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::super::Triangle;
use super::fit::Fit;
use super::shapes::quad;

/// Points across a sheet from one side to the other.
const ACROSS: usize = 11;

/// A sheet over the back.
pub(super) struct Sheet<'a> {
    /// Each row's place along the trunk, as a share of it, and how high its top stands
    /// off the back there.
    pub(super) rows: &'a [(f32, f32)],
    /// How far down each side from the top of the back it hangs, in quarter turns.
    pub(super) down: f32,
    pub(super) thick: f32,
    /// How far it lies off the skin, over what is under it.
    pub(super) over: f32,
    /// The places along the trunk between which it is open, but for its sides.
    pub(super) open: Option<[f32; 2]>,
}

/// How far down its side a sheet's opening goes, as a share of the way.
const OPEN: f32 = 0.55;

impl Sheet<'_> {
    /// The points of its underside and its top at a row.
    fn row(&self, fit: &Fit, (share, high): (f32, f32)) -> [[Vec3; 2]; ACROSS] {
        let (middle, half) = (fit.middle(share), fit.half(share));
        let up = -fit.axes.front;
        std::array::from_fn(|at| {
            let angle = turn(at) * self.down * PI / 2.0;
            let way = (Vec3::X * half.x * angle.sin() + up * half.y * angle.cos()).normalize();
            // Full height over the back, thin at its lower edges.
            let high = high * (turn(at) * PI / 2.0).cos().max(0.0).sqrt();
            [self.over, self.over + self.thick + high].map(|out| fit.on(middle, way, out))
        })
    }

    /// Whether there is any of it between these rows and points.
    fn covers(&self, row: i32, at: i32) -> bool {
        if row < 0 || at < 0 || row > self.rows.len() as i32 - 2 || at > ACROSS as i32 - 2 {
            return false;
        }
        let (row, at) = (row as usize, at as usize);
        let share = (self.rows[row].0 + self.rows[row + 1].0) / 2.0;
        let side = (turn(at) + turn(at + 1)).abs() / 2.0;
        !(self.open).is_some_and(|[from, to]| (from..to).contains(&share) && side < OPEN)
    }

    pub(super) fn build(&self, triangles: &mut Vec<Triangle>, fit: &Fit) {
        let rows: Vec<_> = (self.rows.iter().map(|row| self.row(fit, *row))).collect();
        let cells = (0..rows.len() as i32 - 1)
            .flat_map(|row| (0..ACROSS as i32 - 1).map(move |at| (row, at)));
        for (row, at) in cells.filter(|(row, at)| self.covers(*row, *at)) {
            let [r, a] = [row as usize, at as usize];
            let corners = [
                rows[r][a],
                rows[r][a + 1],
                rows[r + 1][a + 1],
                rows[r + 1][a],
            ];
            let mean = |side: usize| corners.iter().map(|c| c[side]).sum::<Vec3>() / 4.0;
            quad(
                triangles,
                corners.map(|corner| corner[1]),
                mean(1) - mean(0),
            );
            // Its edges, where nothing carries it on, let into what is under it.
            let beside = [(row - 1, at), (row, at + 1), (row + 1, at), (row, at - 1)];
            for (edge, (row, at)) in beside.into_iter().enumerate() {
                if self.covers(row, at) {
                    continue;
                }
                let [p, q] = [corners[edge], corners[(edge + 1) % 4]];
                let sunk = |[under, top]: [Vec3; 2]| {
                    under - (top - under).normalize_or(Vec3::Y) * fit.clear * 2.0
                };
                let away = (p[1] + q[1]) / 2.0 - mean(1);
                quad(triangles, [sunk(p), sunk(q), q[1], p[1]], away);
            }
        }
    }
}

/// How far across a point is: -1 at one edge, 1 at the other.
fn turn(at: usize) -> f32 {
    at as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0
}

/// Evenly spread flat rows between two places.
pub(super) fn rows<const N: usize>([from, to]: [f32; 2]) -> [(f32, f32); N] {
    std::array::from_fn(|at| (from + (to - from) * at as f32 / (N - 1) as f32, 0.0))
}
