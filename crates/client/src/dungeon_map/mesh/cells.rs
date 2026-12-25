//! What stands at a remembered cell, and flat open cells or stairs.

use crate::dungeon_map::liquid::LooksLiquid;
use bevy::prelude::*;
use shared::dungeon::Cell;
use shared::protocol::SeenStairs;

use super::super::CELL_SIZE;
use super::super::field;
use super::super::furniture::build_furniture;
use super::super::holes::build_hole;
use super::super::liquid::{FULL_DEPTH, build_cell};
use super::super::rampart;
use super::super::stairs::{build_stairs, hides_viewer};
use super::super::town;
use super::super::walls::{Layers, Scene, build_opening, build_secret_door, build_wall};
use super::{MEMORY_SHADE, Surface, corner_light, with_ambient};

/// How water frozen by a spell (`Cell::Ice`) tints the floor's tile.
const ICE_TINT: Vec3 = Vec3::new(0.72, 0.9, 1.2);

/// How much darker the ice's sides are, where it meets water.
const ICE_SIDE: f32 = 0.75;

/// Whatever stands at a remembered cell.
pub(super) fn build_cell_at(
    layers: &mut Layers,
    scene: &Scene,
    stairs: &[SeenStairs],
    (x, y): (i64, i64),
) {
    let level = scene.level;
    let cell = level.cell(x, y);
    if rampart::build_rampart(layers, scene, (x, y)) {
        // A wall round a site, and its gates (which draw their own floor).
        if level.is_wall(x, y) {
            build_ground(layers, scene, (x, y));
        }
    } else if level.is_wall(x, y) {
        // A town's buildings are drawn whole, in `build`; seen from the
        // wilderness, which isn't told them, as walls.
        if level.room(x, y).is_none() || scene.buildings.is_empty() {
            build_wall(layers, scene, (x, y));
            // Only sent to truesight: otherwise it arrives as a wall.
            build_secret_door(layers, scene, (x, y));
        }
    } else if cell.is_road() {
        town::build_flat(layers, scene, (x, y));
    } else if cell == Cell::Garden {
        // Ground of its own (`outdoor_ground`), with hedges round it.
        build_open_cell(layers, scene, (x, y), None);
        town::build_hedges(layers, scene, (x, y));
    } else if level.is_opening(x, y) {
        build_opening(layers, scene, (x, y));
    } else if cell == Cell::Air {
        // Open space beside an upper floor: nothing of its own.
    } else if cell == Cell::Hole {
        build_hole(layers, scene, (x, y));
    } else if cell == Cell::Field {
        // Its ground is `outdoor_ground`'s, by the field's stage.
        build_open_cell(layers, scene, (x, y), None);
        field::build_pen(layers, scene, (x, y));
    } else if matches!(cell, Cell::Grass | Cell::Tree)
        || (scene.wilderness && cell == Cell::WorldGate)
    {
        // Ground of its own (trees are `trees`' models).
        build_open_cell(layers, scene, (x, y), None);
    } else {
        let found = stairs.iter().find(|s| (s.x, s.y) == (x, y));
        build_open_cell(layers, scene, (x, y), found);
        field::build_fence(layers, scene, (x, y));
        build_furniture(layers, scene, (x, y));
    }
}

/// The land's own ground over a whole cell, as under a wall round a site.
fn build_ground(layers: &mut Layers, scene: &Scene, (x, y): (i64, i64)) {
    let centre = scene.centre(x, y);
    let half = CELL_SIZE / 2.0;
    let ground = Surface::Ground.index();
    if !scene.sight.is_seen(x, y) {
        let shade = Vec3::splat(MEMORY_SHADE);
        layers.memory[ground].quad(centre, Vec3::Y, Vec3::NEG_Z, (half, half), |_| shade);
        return;
    }
    let light = scene.light;
    let lit = |p| with_ambient(corner_light(scene, p).unwrap_or(light.at(x, y)));
    layers.solid[ground].quad(centre, Vec3::Y, Vec3::NEG_Z, (half, half), lit);
}

/// A flat open cell, or stairs: lit if in sight, otherwise as memory.
pub(super) fn build_open_cell(
    layers: &mut Layers,
    scene: &Scene,
    (x, y): (i64, i64),
    stairs: Option<&SeenStairs>,
) {
    let Scene { level, light, .. } = *scene;
    if level.cell(x, y).looks_liquid() {
        build_cell(layers, scene, (x, y));
        return;
    }
    let centre = scene.centre(x, y);
    // A World Gate's floor in the wilderness is the land's own ground.
    let surface = match level.cell(x, y) {
        Cell::WorldGate if scene.wilderness => Surface::Ground,
        cell => Surface::of_flat(cell),
    };
    if !scene.sight.is_seen(x, y) {
        let shade = Vec3::splat(MEMORY_SHADE);
        match stairs {
            Some(found) => build_stairs(
                &mut layers.memory,
                None,
                &mut layers.outlined,
                (found, centre),
                surface,
                shade,
                &|_| shade,
            ),
            None => {
                let half = CELL_SIZE / 2.0;
                layers.memory[surface.index()].quad(
                    centre,
                    Vec3::Y,
                    Vec3::NEG_Z,
                    (half, half),
                    |_| shade,
                );
            }
        }
        return;
    }
    let floor_light = |p| corner_light(scene, p).unwrap_or(light.at(x, y));
    match stairs {
        Some(found) => {
            let lit = with_ambient(light.at(x, y));
            let floor_colour = |p| with_ambient(floor_light(p));
            // Measured from their ground, on raised land.
            let camera = scene.camera - Vec3::Y * scene.ground(x, y);
            let through = hides_viewer(found, scene.views, (camera, scene.origin))
                .then_some(&mut layers.stairs_through[..]);
            build_stairs(
                &mut layers.solid,
                through,
                &mut layers.outlined,
                (found, centre),
                surface,
                lit,
                &floor_colour,
            );
        }
        None => {
            // Water frozen by a spell: the floor's tile, icy blue.
            let tint = if level.cell(x, y) == Cell::Ice {
                ICE_TINT
            } else {
                Vec3::ONE
            };
            // After the ambient light, which would wash it out at night.
            let lit = |p| with_ambient(floor_light(p)) * tint;
            let half = CELL_SIZE / 2.0;
            layers.solid[surface.index()].quad(centre, Vec3::Y, Vec3::NEG_Z, (half, half), lit);
            if level.cell(x, y) == Cell::Ice {
                build_ice_sides(layers, scene, ((x, y), centre), &lit);
            }
        }
    }
}

/// The sides of the ice at `(x, y)` where it meets water, down to its bed.
fn build_ice_sides(
    layers: &mut Layers,
    scene: &Scene,
    ((x, y), centre): ((i64, i64), Vec3),
    lit: &dyn Fn(Vec3) -> Vec3,
) {
    let (half, down) = (CELL_SIZE / 2.0, FULL_DEPTH / 2.0);
    for (dx, dy) in [(0_i64, -1_i64), (1, 0), (0, 1), (-1, 0)] {
        if !scene.level.cell(x + dx, y + dy).looks_liquid() {
            continue;
        }
        let out = Vec3::new(dx as f32, 0.0, dy as f32);
        let middle = centre + out * half - Vec3::Y * down;
        let shaded = |p| lit(p) * ICE_SIDE;
        let floor = &mut layers.solid[Surface::of_flat(Cell::Ice).index()];
        floor.quad(middle, out, Vec3::Y, (half, down), shaded);
    }
}
