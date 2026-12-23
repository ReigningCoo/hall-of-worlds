//! The small cubes a skin's surface is found in (`surface.rs`): how far each corner is
//! outside the skin, over the body's left half. Only blocks of cubes near the skin are
//! worked out corner by corner.

use bevy::prelude::*;

use super::blend::Blend;

/// How many cubes the left half of a skin passes through, about: each is two triangles
/// on both sides. The same for every animal, however lean or stout, and few enough to
/// keep one within three times the triangles of the tubes it was once drawn with.
const CROSSED: f32 = 740.0;
/// Cubes along the longest side of the box a skin is in for a first rough look at how
/// much surface it has.
const ROUGH: f32 = 18.0;
/// Corners along a block's side; one near the skin is cut in eight, down to blocks of
/// two each way.
const BLOCK: usize = 4;
/// How many of a block's half diagonals and how many cubes more its middle must be off
/// the skin for the whole block to be: more than it would seem, as solids only tell
/// nearly how far off they are. With less, holes and lumps show (a test tells).
const CLEAR: (f32, f32) = (1.7, 1.5);
/// How long a cube is across the body, up and along it beside or under the head, as
/// shares of its length elsewhere: a muzzle is little thicker than a cube.
const FINE: [f32; 3] = [0.8, 0.7, 0.6];

pub(super) struct Grid {
    /// Where the planes between the cubes are, each way.
    lines: [Vec<f32>; 3],
    /// A cube's side, in millimetres, away from the head.
    pub(super) cube: f32,
    /// How many corners there are each way.
    pub(super) size: [usize; 3],
    outside: Vec<f32>,
}

impl Grid {
    /// The cubes for this skin, as small as its triangles allow.
    pub(super) fn of(blend: &Blend) -> Self {
        let [low, high] = blend.bounds();
        let rough = (high - low).max_element() / ROUGH;
        let crossed = Grid::with(blend, rough).crossed();
        Grid::with(
            blend,
            rough * (crossed as f32 / (CROSSED * (1.0 + blend.more))).sqrt(),
        )
    }

    fn with(blend: &Blend, cube: f32) -> Self {
        let [low, high] = blend.bounds();
        // From half a cube past the middle, so the two halves join on it.
        let [from, to] = blend.fine;
        let lines = std::array::from_fn(|way| {
            let first = match way {
                0 => -cube * step_at(way, 0.0, from, to) / 2.0,
                _ => low[way] - cube,
            };
            let mut lines = vec![first];
            while lines[lines.len() - 1] < high[way] + cube {
                let last = lines[lines.len() - 1];
                lines.push(last + cube * step_at(way, last, from, to));
            }
            lines
        });
        let size = lines.each_ref().map(Vec::len);
        let mut grid = Grid {
            lines,
            cube,
            size,
            outside: vec![0.0; size.iter().product()],
        };
        let [wide, tall, long] = size;
        for z in (0..long).step_by(BLOCK) {
            for y in (0..tall).step_by(BLOCK) {
                for x in (0..wide).step_by(BLOCK) {
                    grid.block(blend, [x, y, z], BLOCK);
                }
            }
        }
        grid
    }

    /// Works out the block from this corner, `side` corners each way.
    fn block(&mut self, blend: &Blend, from: [usize; 3], side: usize) {
        if (0..3).any(|way| from[way] >= self.size[way]) {
            return;
        }
        let last = std::array::from_fn(|way| (from[way] + side - 1).min(self.size[way] - 1));
        let (low, high) = (self.corner(from), self.corner(last));
        let middle = blend.outside((low + high) / 2.0);
        let clear = middle.abs() > low.distance(high) / 2.0 * CLEAR.0 + self.cube * CLEAR.1;
        if !clear && side > 2 {
            let on = side / 2;
            for part in 0..8 {
                let [x, y, z] = from;
                let at = [
                    x + (part & 1) * on,
                    y + (part >> 1 & 1) * on,
                    z + (part >> 2) * on,
                ];
                self.block(blend, at, on);
            }
            return;
        }
        let to: [usize; 3] = std::array::from_fn(|way| (from[way] + side).min(self.size[way]));
        for z in from[2]..to[2] {
            for y in from[1]..to[1] {
                for x in from[0]..to[0] {
                    let index = self.index([x, y, z]);
                    self.outside[index] = match clear {
                        true => middle,
                        false => blend.outside(self.corner([x, y, z])),
                    };
                }
            }
        }
    }

    /// How many cubes the skin passes through.
    fn crossed(&self) -> usize {
        let [wide, tall, long] = self.size.map(|side| 0..side - 1);
        (long.flat_map(|z| tall.clone().map(move |y| (y, z))))
            .flat_map(|(y, z)| wide.clone().map(move |x| [x, y, z]))
            .filter(|at| self.crossing(*at).is_some())
            .count()
    }

    pub(super) fn len(&self) -> usize {
        self.outside.len()
    }

    fn corner(&self, [x, y, z]: [usize; 3]) -> Vec3 {
        Vec3::new(self.lines[0][x], self.lines[1][y], self.lines[2][z])
    }

    pub(super) fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        x + self.size[0] * (y + self.size[1] * z)
    }

    pub(super) fn inside(&self, at: [usize; 3]) -> bool {
        self.outside[self.index(at)] < 0.0
    }

    /// The middle of where the skin crosses the edges of the cube from this corner,
    /// if it does.
    pub(super) fn crossing(&self, [x, y, z]: [usize; 3]) -> Option<Vec3> {
        let corner = |at: usize| [x + (at & 1), y + (at >> 1 & 1), z + (at >> 2)];
        let values: [f32; 8] = std::array::from_fn(|at| self.outside[self.index(corner(at))]);
        let within = values.iter().filter(|value| **value < 0.0).count();
        if within == 0 || within == 8 {
            return None;
        }
        let (mut sum, mut count) = (Vec3::ZERO, 0.0);
        for from in 0..8 {
            for step in [1, 2, 4] {
                let to = from | step;
                let (a, b) = (values[from], values[to]);
                if to != from && (a < 0.0) != (b < 0.0) {
                    let (p, q) = (self.corner(corner(from)), self.corner(corner(to)));
                    sum += p.lerp(q, a / (a - b));
                    count += 1.0;
                }
            }
        }
        Some(sum / count)
    }
}

/// How long the next cube from here is, in cubes, one way: shorter in the head's range.
fn step_at(way: usize, at: f32, from: Vec3, to: Vec3) -> f32 {
    match (from[way]..to[way]).contains(&at) {
        true => FINE[way],
        false => 1.0,
    }
}

#[cfg(test)]
mod tests;
