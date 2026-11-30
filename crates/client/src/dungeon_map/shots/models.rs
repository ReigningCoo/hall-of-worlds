//! What flies, as a model for the map: the item's pieces
//! (`item_art::flying_pieces`) put together as one shell at creatures'
//! scale (a little larger, so an arrow can be seen), simplified, with its
//! black outline. Built once per look.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::item::Item;

use crate::item_art::{Look, flying_pieces, look_of};
use crate::plants::Shell;
use crate::view3d::MODEL_SCALE;

/// World units a millimetre of what flies is drawn: creatures' scale, made
/// larger to be seen.
const SCALE: f32 = MODEL_SCALE * 1.6;
/// How fine the map's copy is (`Shell::simplify`), in world units.
const GRID: f32 = 0.08;

/// One look's meshes.
#[derive(Clone, Debug)]
pub(in crate::dungeon_map) struct ShotMeshes {
    pub(super) fill: Handle<Mesh>,
    pub(super) outline: Handle<Mesh>,
}

/// Models built so far, by look; `None` for one with nothing to draw.
#[derive(Resource, Default)]
pub(in crate::dungeon_map) struct ShotModels(HashMap<Look, Option<ShotMeshes>>);

impl ShotModels {
    /// The model of `item`, built if it hasn't been.
    pub(super) fn get(&mut self, item: &Item, meshes: &mut Assets<Mesh>) -> Option<ShotMeshes> {
        let look = look_of(item)?;
        let built = self.0.entry(look).or_insert_with(|| {
            let shell = shot_shell(item)?;
            Some(ShotMeshes {
                fill: meshes.add(shell.fill()),
                outline: meshes.add(shell.outline(0.4)),
            })
        });
        built.clone()
    }
}

/// What flies as one shell, its middle at the origin, its point along +y,
/// in world units; `None` if it has no pieces.
pub(in crate::dungeon_map) fn shot_shell(item: &Item) -> Option<Shell> {
    let mut shell = Shell::default();
    for piece in flying_pieces(item) {
        shell.add(&piece.mesh, piece.place, piece.colour);
    }
    if shell.is_empty() {
        return None;
    }
    for point in &mut shell.positions {
        *point *= SCALE;
    }
    shell.simplify(GRID);
    Some(shell)
}
