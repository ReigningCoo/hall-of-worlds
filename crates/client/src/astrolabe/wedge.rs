//! The wedge itself: a low plinth against the wall and a block on it whose
//! every face leans inwards, the front the most; and that front as a surface of
//! its own to put things on (`Front`).

use bevy::prelude::*;

use super::shape::{BLACK, STONE, Shape};
use crate::dungeon_map::CELL_SIZE;

/// How high it stands, in cells.
pub const HEIGHT: f32 = 1.12;
/// The plinth's height, and how far it reaches either side of the middle.
const PLINTH: f32 = 0.07;
const PLINTH_HALF: f32 = 1.4;
/// Its back, just off the wall behind its cells, and its front: as far out as
/// it blocks (`clearance::FURNITURE_FRONT`).
pub(super) const BACK: f32 = -0.94;
pub(super) const FRONT: f32 = 0.25;
/// The block at its foot and at its top: how far it reaches either side, and
/// its back and front.
const FOOT: (f32, f32, f32) = (1.34, -0.93, 0.21);
const TOP: (f32, f32, f32) = (1.14, -0.84, -0.5);

/// How far its black outline stands out, in cells: as other models' does.
const OUTLINE: f32 = 0.45 / CELL_SIZE;

/// A block between two levels, each `(height, (half its width, back, front))`.
#[derive(Clone, Copy)]
struct Block {
    low: (f32, (f32, f32, f32)),
    high: (f32, (f32, f32, f32)),
}

const BLOCKS: [Block; 2] = [
    Block {
        low: (0.0, (PLINTH_HALF, BACK, FRONT)),
        high: (PLINTH, (PLINTH_HALF - 0.02, BACK, FRONT - 0.02)),
    },
    Block {
        low: (PLINTH, FOOT),
        high: (HEIGHT, TOP),
    },
];

impl Block {
    /// Its corners: round its foot, then its top, from the back left.
    fn corners(&self) -> [Vec3; 8] {
        let round = |(y, (half, back, front)): (f32, (f32, f32, f32))| {
            [(-half, back), (half, back), (half, front), (-half, front)]
                .map(|(x, z)| Vec3::new(x, y, z))
        };
        let (low, high) = (round(self.low), round(self.high));
        [
            low[0], low[1], low[2], low[3], high[0], high[1], high[2], high[3],
        ]
    }

    /// Its faces' corners: back, right, front, left, top, bottom.
    const FACES: [[usize; 4]; 6] = [
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
        [4, 5, 6, 7],
        [0, 1, 2, 3],
    ];

    fn normals(&self) -> [Vec3; 6] {
        let corners = self.corners();
        let middle = corners.iter().sum::<Vec3>() / 8.0;
        Self::FACES.map(|[a, b, c, _]| {
            let normal = (corners[b] - corners[a])
                .cross(corners[c] - corners[a])
                .normalize();
            normal * (corners[a] - middle).dot(normal).signum()
        })
    }

    /// Its corners once every face has moved out by `width`.
    fn grown(&self, width: f32) -> [Vec3; 8] {
        let normals = self.normals();
        let mut corners = self.corners();
        for (at, corner) in corners.iter_mut().enumerate() {
            let mut meeting = (0..6).filter(|&face| Self::FACES[face].contains(&at));
            let mut next = || normals[meeting.next().expect("three faces meet")];
            let rows = Mat3::from_cols(next(), next(), next()).transpose();
            *corner += rows.inverse() * Vec3::splat(width);
        }
        corners
    }
}

/// The stone.
pub(super) fn stone(shape: &mut Shape) {
    for block in BLOCKS {
        let corners = block.corners();
        // Its bottom is never seen.
        for (face, normal) in Block::FACES.iter().zip(block.normals()).take(5) {
            shape.face(&face.map(|at| corners[at]), normal, STONE);
        }
    }
}

/// Its black outline, to be drawn from inside only.
pub(super) fn outline() -> Shape {
    let mut shape = Shape::default();
    for block in BLOCKS {
        let corners = block.grown(OUTLINE);
        for (face, normal) in Block::FACES.iter().zip(block.normals()) {
            shape.face(&face.map(|at| corners[at]), normal, BLACK);
        }
    }
    shape
}

/// The block's leaning front: places on it are `x` along it and `y` up its
/// slope from its foot.
#[derive(Clone, Copy)]
pub(super) struct Front {
    foot: Vec3,
    up: Vec3,
    pub(super) normal: Vec3,
}

impl Front {
    pub(super) fn new() -> Self {
        let foot = Vec3::new(0.0, PLINTH, FOOT.2);
        let slope = Vec3::new(0.0, HEIGHT, TOP.2) - foot;
        let up = slope.normalize();
        Self {
            foot,
            up,
            normal: Vec3::X.cross(up),
        }
    }

    /// A place on it, `off` its surface.
    pub(super) fn at(&self, place: Vec2, off: f32) -> Vec3 {
        self.foot + Vec3::X * place.x + self.up * place.y + self.normal * off
    }

    /// How far it goes up its slope.
    #[cfg(test)]
    pub(super) fn length(&self) -> f32 {
        Vec2::new(HEIGHT - PLINTH, FOOT.2 - TOP.2).length()
    }

    /// How far it reaches either side of its middle, `up` its slope.
    #[cfg(test)]
    pub(super) fn half_width(&self, up: f32) -> f32 {
        FOOT.0 + (TOP.0 - FOOT.0) * up / self.length()
    }
}
