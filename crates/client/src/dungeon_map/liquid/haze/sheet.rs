//! The haze's mesh: over each lava cell in sight a top `HEIGHT` up, and a
//! side wherever the lava in sight ends (not against a wall, where it would
//! only stand in the stone), rising from the floor. Each vertex's first
//! picture coordinate is how strong the haze is there.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::dungeon::{Cell, Level, Sight};

use super::super::super::CELL_SIZE;
use super::super::super::drawn::cell_centre;
use super::{HEIGHT, TOP};
use crate::common::DrawnGround;

/// The four ways a side can face: east, south, west, north (`x` east, `z`
/// south), with the neighbour's step.
const SIDES: [((i64, i64), Vec3); 4] = [
    ((1, 0), Vec3::X),
    ((0, 1), Vec3::Z),
    ((-1, 0), Vec3::NEG_X),
    ((0, -1), Vec3::NEG_Z),
];

/// The haze over the lava in `sight`, or `None` if there is none.
pub(super) fn sheet(level: &Level, sight: &Sight, ground: &DrawnGround) -> Option<Mesh> {
    let hazy = |x: i64, y: i64| {
        level.contains(x, y) && level.cell(x, y) == Cell::Lava && sight.is_seen(x, y)
    };
    let mut sheet = Sheet::default();
    let (min_x, min_y, width, height) = level.bounds();
    for y in min_y..min_y + height {
        for x in min_x..min_x + width {
            if !hazy(x, y) {
                continue;
            }
            let floor = ground.height_of(x, y) * CELL_SIZE;
            let centre = cell_centre(ground.origin, x, y) + Vec3::Y * floor;
            sheet.top(centre);
            for ((dx, dy), out) in SIDES {
                let (nx, ny) = (x + dx, y + dy);
                if !hazy(nx, ny) && !(level.contains(nx, ny) && level.is_wall(nx, ny)) {
                    sheet.side(centre, out);
                }
            }
        }
    }
    (!sheet.indices.is_empty()).then(|| sheet.into_mesh())
}

#[derive(Default)]
struct Sheet {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    strengths: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Sheet {
    /// The top over a cell whose floor's middle is `centre`.
    fn top(&mut self, centre: Vec3) {
        let half = CELL_SIZE / 2.0;
        let up = centre + Vec3::Y * HEIGHT;
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, z)| up + Vec3::new(x * half, 0.0, z * half));
        self.quad(corners, Vec3::Y, [TOP; 4]);
    }

    /// The side of a cell facing `out`, from its floor to the top.
    fn side(&mut self, centre: Vec3, out: Vec3) {
        let half = CELL_SIZE / 2.0;
        let edge = centre + out * half;
        let along = Vec3::Y.cross(out) * half;
        let rise = Vec3::Y * HEIGHT;
        let corners = [
            edge - along,
            edge + along,
            edge + along + rise,
            edge - along + rise,
        ];
        self.quad(corners, out, [1.0, 1.0, TOP, TOP]);
    }

    fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, strengths: [f32; 4]) {
        let first = self.positions.len() as u32;
        for (corner, strength) in corners.into_iter().zip(strengths) {
            self.positions.push(corner.to_array());
            self.normals.push(normal.to_array());
            self.strengths.push([strength, 0.0]);
        }
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.strengths)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}
