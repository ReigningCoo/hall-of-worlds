//! What throws a level's shadows (`sun_shadows::standing`), as one mesh:
//! everything of the building kind standing on remembered cells in or beside
//! the open, whole and full height wherever the camera is. Made by the same
//! builders as what is drawn, where those don't mind the camera.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::dungeon::{Cell, Level, Sight};
use shared::site::{BuildingLook, FieldLook, WallLook};
use std::collections::{BTreeMap, BTreeSet};

use super::super::daylight::under_sky;
use super::super::theme::Shape;
use super::super::walls::{Above, Layers, Scene, cast_opening, cast_wall};
use super::super::{field, furniture, rampart, town};
use super::{Builder, LightGrid, Marks};
use crate::common::DrawnGround;

/// Faces no higher than this over their ground lie flat on it: floors and
/// rugs, which throw no shadow.
const FLAT: f32 = 0.5;

/// A level as its casters are built from it: only what is `remembered`.
pub struct Casting<'a> {
    pub level: &'a Level,
    pub remembered: &'a Sight,
    pub buildings: &'a [BuildingLook],
    pub fields: &'a [FieldLook],
    pub walls: &'a [WallLook],
    /// The floor standing on its walls.
    pub above: Above<'a>,
    /// Whether water and lava have the sky over them (`daylight::open_air`).
    pub open_air: bool,
    /// The ground it stands on; none: flat, drawn from its own count.
    pub heights: Option<&'a DrawnGround>,
}

impl Casting<'_> {
    /// The remembered cells with something on them that throws a shadow
    /// (buildings, drawn whole, by their walls).
    pub fn cells(&self) -> Vec<(i64, i64)> {
        let (min_x, min_y, width, height) = self.level.bounds();
        (min_y..min_y + height)
            .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
            .filter(|&(x, y)| self.remembered.is_seen(x, y) && self.stands(x, y))
            .collect()
    }

    fn stands(&self, x: i64, y: i64) -> bool {
        let level = self.level;
        if level.is_wall(x, y) || level.is_opening(x, y) {
            return self.beside_open(x, y);
        }
        match level.cell(x, y) {
            Cell::Garden | Cell::Field | Cell::Fence | Cell::FieldGate => true,
            cell => under_sky(cell, self.open_air) && level.furniture_at(x, y).is_some(),
        }
    }

    /// Whether a cell beside or cornering `(x, y)` is open to the sky, or the
    /// air beside an upper floor: walls further in throw shadows only where
    /// no sun is.
    fn beside_open(&self, x: i64, y: i64) -> bool {
        let level = self.level;
        (-1..=1).any(|dy| {
            (-1..=1).any(|dx| {
                let (x, y) = (x + dx, y + dy);
                let open = |cell| cell == Cell::Air || under_sky(cell, self.open_air);
                level.contains(x, y) && open(level.cell(x, y))
            })
        })
    }

    /// The mesh of what stands on `cells` (its own, from `cells`), if
    /// anything does.
    pub fn build(&self, cells: &[(i64, i64)]) -> Option<Mesh> {
        let mut layers = Layers::default();
        let (light, leaves) = (LightGrid::filled(self.level, Vec3::ONE), BTreeMap::new());
        let scene = Scene {
            level: self.level,
            views: &[],
            // All it knows, so all of it is built into the solid meshes.
            sight: self.remembered,
            light: &light,
            camera: Vec3::ZERO,
            shape: Shape::Built,
            buildings: self.buildings,
            lit_buildings: &BTreeSet::new(),
            fields: self.fields,
            walls: self.walls,
            wilderness: false,
            heights: self.heights,
            origin: self.heights.map_or_else(Default::default, |h| h.origin),
            leaves: &leaves,
            open_below: false,
            above: self.above,
            casting: true,
        };
        for &cell in cells {
            let marks = Marks::of(&layers);
            stand(&mut layers, &scene, cell);
            marks.drape(&mut layers, |at| scene.surface(at));
        }
        town::build_buildings(&mut layers, &scene);
        standing_mesh(&layers.solid)
    }
}

/// What stands at one of `Casting::cells`.
fn stand(layers: &mut Layers, scene: &Scene, (x, y): (i64, i64)) {
    let level = scene.level;
    if rampart::build_rampart(layers, scene, (x, y)) {
        return;
    }
    if level.is_wall(x, y) {
        // A town's buildings are built whole.
        if level.room(x, y).is_none() || scene.buildings.is_empty() {
            cast_wall(layers, scene, (x, y));
        }
        return;
    }
    if level.is_opening(x, y) {
        cast_opening(layers, scene, (x, y));
        return;
    }
    match level.cell(x, y) {
        Cell::Garden => town::build_hedges(layers, scene, (x, y)),
        Cell::Field => field::build_pen(layers, scene, (x, y)),
        Cell::Fence | Cell::FieldGate => field::build_fence(layers, scene, (x, y)),
        _ => {}
    }
    furniture::build_furniture(layers, scene, (x, y));
}

/// Every four-cornered face that stands up from the ground, as one mesh.
fn standing_mesh(solid: &[Builder]) -> Option<Mesh> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    for builder in solid {
        let faces = builder.positions.as_chunks::<4>().0;
        for (corners, bases) in faces.iter().zip(builder.bases.as_chunks::<4>().0) {
            let flat = (corners.iter().zip(bases)).all(|(at, base)| at[1] - base < FLAT);
            if !flat {
                positions.extend(corners);
            }
        }
    }
    if positions.is_empty() {
        return None;
    }
    let faces = positions.len() as u32 / 4;
    let indices = (0..faces).flat_map(|face| [0, 1, 2, 0, 2, 3].map(|corner| face * 4 + corner));
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    Some(
        mesh.with_inserted_indices(Indices::U32(indices.collect()))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions),
    )
}

#[cfg(test)]
mod tests;
