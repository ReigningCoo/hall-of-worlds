//! Triangles for the Astrolabe's models, in cells: `x` to the right along it as
//! it is looked at, `y` up and `z` out towards whoever looks.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::common::{lightness, sepia};
use crate::dungeon_map::CELL_SIZE;
use crate::hall_view::stone_coords;

pub(super) type Rgb = [u8; 3];

/// The gates' own stone and gold (`hall_view`'s `gate.rs`).
pub(super) const STONE: Rgb = [214, 208, 198];
pub(super) const GOLD: Rgb = [232, 190, 84];
pub(super) const BLACK: Rgb = [0, 0, 0];

#[derive(Clone, Default)]
pub(super) struct Shape {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    colours: Vec<Rgb>,
}

impl Shape {
    /// A triangle seen from the side `normal` points to.
    pub(super) fn triangle(&mut self, [a, b, c]: [Vec3; 3], normal: Vec3, colour: Rgb) {
        let faces = (b - a).cross(c - a).dot(normal) >= 0.0;
        let corners = if faces { [a, b, c] } else { [a, c, b] };
        for corner in corners {
            self.positions.push(corner);
            self.normals.push(normal);
            self.colours.push(colour);
        }
    }

    /// A flat, convex face, its corners in order.
    pub(super) fn face(&mut self, corners: &[Vec3], normal: Vec3, colour: Rgb) {
        for pair in corners[1..].windows(2) {
            self.triangle([corners[0], pair[0], pair[1]], normal, colour);
        }
    }

    #[cfg(test)]
    pub(super) fn corners(&self) -> &[Vec3] {
        &self.positions
    }

    /// As a mesh, with the coordinates its veins are worked out from.
    pub(super) fn mesh(&self) -> Mesh {
        self.mesh_in(|colour| colour.map(|part| f32::from(part) / 255.0))
    }

    /// As remembered: sepia, its shape shaded in.
    pub(super) fn sepia_mesh(&self) -> Mesh {
        let light = Vec3::new(-0.3, 0.8, 0.5).normalize();
        let mut shaded = self.clone();
        for (colour, normal) in shaded.colours.iter_mut().zip(&self.normals) {
            let shade = 0.5 + 0.4 * normal.dot(light).max(0.0);
            *colour = colour.map(|part| (f32::from(part) * shade) as u8);
        }
        shaded.mesh_in(|colour| sepia(lightness(colour.map(|part| f32::from(part) / 255.0))))
    }

    fn mesh_in(&self, colour: impl Fn(Rgb) -> [f32; 3]) -> Mesh {
        let colours: Vec<[f32; 4]> = (self.colours.iter())
            .map(|&rgb| {
                let [r, g, b] = colour(rgb);
                Color::srgb(r, g, b).to_linear().to_f32_array()
            })
            .collect();
        let positions: Vec<Vec3> = self.positions.iter().map(|&p| p * CELL_SIZE).collect();
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32((0..self.positions.len() as u32).collect()));
        stone_coords(mesh, CELL_SIZE)
    }
}
