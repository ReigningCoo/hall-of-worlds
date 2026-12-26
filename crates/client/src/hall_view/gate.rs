//! Models of World Gates: a frame by the gate's design (`GateDesign`), a little
//! wider inside than a tile, and its code in runes along the top. The same
//! models serve the Hall of Worlds and, later, World Gate pois on the world
//! map.
//!
//! Units are cells: `x` along the frame, `y` up from the ground, `z` through
//! it, the gate standing on the origin. Shading is baked into the colours, so
//! they suit unlit materials, as the dungeon view's are.

mod detail;
mod frame;
mod moulding;
mod outline;
mod profile;
mod runes;
mod steps;
mod water;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::hall::{GateCode, GateDesign};
use std::collections::HashMap;

use self::detail::Detail;
use super::stone::THROUGH;

/// Light on the faces, and the light they always get.
const LIGHT: [f32; 3] = [-0.45, 0.8, 0.4];
const AMBIENT: f32 = 0.55;

type Rgb = [u8; 3];

/// The frame's stone, the dark marble of its rune band, the gold beads either
/// side of that, and the runes' gold.
const STONE: Rgb = [214, 208, 198];
const BAND: Rgb = [56, 58, 68];
const BEAD: Rgb = [226, 180, 78];
const RUNE_GOLD: Rgb = [232, 190, 84];

/// Triangles with a normal and colour at each corner.
#[derive(Default)]
pub struct GateModel {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    /// Where each corner is in the stone, for its veins (`stone::stone_coords`).
    stone: Vec<Vec2>,
    colours: Vec<Rgb>,
}

impl GateModel {
    /// A gate's frame, without its runes.
    pub fn frame(design: GateDesign) -> Self {
        let mut model = Self::default();
        frame::build(&mut model, design, Detail::Near);
        model
    }

    /// The same from too far off to see its smaller mouldings, with a quarter
    /// of the triangles or so.
    pub fn far_frame(design: GateDesign) -> Self {
        let mut model = Self::default();
        frame::build(&mut model, design, Detail::Far);
        model
    }

    /// A gate's runes, to show over its frame (`frame`) when near enough to
    /// read.
    pub fn runes(design: GateDesign, code: GateCode) -> Self {
        let mut model = Self::default();
        runes::build(&mut model, design, code);
        model
    }

    /// The sheet of water in its opening, scaled by `scale` (the size of a
    /// cell), with picture coordinates for `water_picture`; draw it from both
    /// sides, see-through.
    pub fn water(design: GateDesign, scale: f32) -> Mesh {
        water::mesh(design, scale)
    }

    /// Blue with paler streaks (orange for a gate the player has gone
    /// through), repeating, to slide downwards over `water`.
    pub(super) fn water_picture(visited: bool) -> Image {
        water::picture(visited)
    }

    /// How far it reaches across from its middle, and how high.
    // For World Gate pois on the world map (owner), which don't exist yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn size(design: GateDesign) -> (f32, f32) {
        frame::size(design)
    }

    /// Corners of each triangle in turn, for drawing it some other way (a
    /// poi's picture on the maps).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn triangles(&self) -> impl Iterator<Item = ([Vec3; 3], Rgb)> + '_ {
        self.positions
            .as_chunks::<3>()
            .0
            .iter()
            .zip(self.colours.as_chunks::<3>().0)
            .map(|(corners, colours)| (*corners, colours[0]))
    }

    /// Two triangles over four corners, facing `normal`.
    fn quad(&mut self, [a, b, c, d]: [Vec3; 4], normal: Vec3, colour: Rgb) {
        let faces = (b - a).cross(c - a).dot(normal) >= 0.0;
        let corners = if faces { [a, b, c, d] } else { [a, d, c, b] };
        self.smooth_quad(corners, [normal; 4], corners.map(in_stone), colour);
    }

    /// Two triangles over four corners in the order they face outwards, each
    /// corner with its own normal and place in the stone; none where a side has
    /// come to nothing.
    fn smooth_quad(
        &mut self,
        corners: [Vec3; 4],
        normals: [Vec3; 4],
        stone: [Vec2; 4],
        colour: Rgb,
    ) {
        for triangle in [[0, 1, 2], [0, 2, 3]] {
            let [a, b, c] = triangle.map(|i| corners[i]);
            if (b - a).cross(c - a).length() < 1e-8 {
                continue;
            }
            for i in triangle {
                self.positions.push(corners[i]);
                self.normals.push(normals[i]);
                self.stone.push(stone[i]);
                self.colours.push(colour);
            }
        }
    }

    /// A mesh of it, scaled by `scale` (the size of a cell), its colours
    /// shaded by how its faces meet the light, for unlit materials.
    pub fn mesh(&self, scale: f32) -> Mesh {
        let light = Vec3::from(LIGHT).normalize();
        self.shaded(scale, |normal| {
            AMBIENT + (1.0 - AMBIENT) * normal.dot(light).max(0.0)
        })
    }

    /// The same in its plain colours, for materials the view lights.
    pub fn lit_mesh(&self, scale: f32) -> Mesh {
        self.shaded(scale, |_| 1.0)
    }

    fn shaded(&self, scale: f32, shade: impl Fn(Vec3) -> f32) -> Mesh {
        // Corners alike in everything are one, for less work drawing them.
        let (corners, indices) = self.welded();
        let normals: Vec<Vec3> = corners.iter().map(|&i| self.normals[i]).collect();
        let colours: Vec<[f32; 4]> = corners
            .iter()
            .map(|&i| (self.normals[i], self.colours[i]))
            .map(|(normal, colour)| {
                let shade = shade(normal);
                let [r, g, b] = colour.map(|c| f32::from(c) / 255.0 * shade);
                Color::srgb(r, g, b).to_linear().to_f32_array()
            })
            .collect();
        let positions: Vec<Vec3> = corners.iter().map(|&i| self.positions[i] * scale).collect();
        let stone: Vec<Vec2> = corners.iter().map(|&i| self.stone[i]).collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, stone)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
    }

    /// The first of each set of corners alike, and which of those each
    /// triangle's corners are.
    fn welded(&self) -> (Vec<usize>, Vec<u32>) {
        let mut made = HashMap::new();
        let mut corners = Vec::new();
        let indices = (0..self.positions.len()).map(|i| {
            let (p, n, s) = (self.positions[i], self.normals[i], self.stone[i]);
            // To a ten-thousandth, as sums done another way round differ.
            let key = [p.x, p.y, p.z, n.x, n.y, n.z, s.x, s.y].map(|v| (v * 1e4).round() as i32);
            *made.entry((key, self.colours[i])).or_insert_with(|| {
                corners.push(i);
                corners.len() as u32 - 1
            })
        });
        let indices = indices.collect();
        (corners, indices)
    }
}

/// Where a point of a face is in the stone: across and up the gate, sliding
/// along as it goes through it.
fn in_stone(p: Vec3) -> Vec2 {
    p.xy() + THROUGH * p.z
}

/// The same for the four corners of a face going from front to back, two in
/// front and the other two behind them: unrolled the way it faces, `out`, from
/// where the front's stone meets it, so its veins run on round that edge and
/// are never drawn out into stripes, whichever way it lies.
fn unrolled(corners: [Vec3; 4], out: Vec2) -> [Vec2; 4] {
    let front = corners.iter().map(|p| p.z).fold(f32::MIN, f32::max);
    corners.map(|p| in_stone(p.xy().extend(front)) + out * (front - p.z))
}

#[cfg(test)]
mod tests;
