//! What a menu of choices on the level is about, outlined while it is open
//! (FAB menu plan PR 3): a gold frame on the ground round each cell of the
//! door, bench, plant, tree, stairs or ground cell, as a creature has the
//! target's reticule and a bag its sparkle. Gone when the menu closes or
//! moves to another thing ("Also here").

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::drawn::cell_centre;
use super::super::{CELL_SIZE, DungeonScene};
use crate::common::{DrawnGround, FabMenu, FabPart, FabThing, HallBend};

/// The frame's colour: the menu's gold.
const GOLD: Color = Color::srgb(1.0, 0.8, 0.25);
/// How wide its sides are, and how far above the ground, in cells.
const SIDE: f32 = 0.06;
const LIFT: f32 = 0.03;

/// The cells to outline for the thing the menu is about: none for a
/// creature or a bag, which show otherwise.
pub(super) fn cells_of(menu: &FabMenu) -> Vec<(i64, i64)> {
    let Some(target) = menu.target() else {
        return Vec::new();
    };
    if matches!(
        target.thing,
        FabThing::Creature(_) | FabThing::Bag(_) | FabThing::Sky
    ) {
        return Vec::new();
    }
    match target.part {
        FabPart::Piece(piece) => piece.cells().collect(),
        FabPart::Astrolabe => shared::inn::astrolabe().cells().collect(),
        _ => target.cell.into_iter().collect(),
    }
}

/// The frame as drawn, the cells it is round, and its look.
#[derive(Default)]
pub(super) struct Drawn {
    entity: Option<Entity>,
    cells: Vec<(i64, i64)>,
    look: Option<Handle<StandardMaterial>>,
}

/// Draws the frame again whenever what the menu is about changes.
#[allow(clippy::too_many_arguments)]
pub(super) fn outline_fab_target(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    menu: Res<FabMenu>,
    (heights, bend): (Res<DrawnGround>, Res<HallBend>),
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut drawn: Local<Drawn>,
) {
    let cells = cells_of(&menu);
    if cells == drawn.cells && !heights.is_changed() {
        return;
    }
    if let Some(entity) = drawn.entity.take() {
        commands.entity(entity).despawn();
    }
    drawn.cells.clone_from(&cells);
    if cells.is_empty() {
        return;
    }
    let look = drawn
        .look
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: GOLD,
                unlit: true,
                ..default()
            })
        })
        .clone();
    let (side, lift) = (SIDE * CELL_SIZE, LIFT * CELL_SIZE);
    let half = CELL_SIZE / 2.0;
    let long = meshes.add(Cuboid::new(CELL_SIZE, lift, side));
    let across = meshes.add(Cuboid::new(side, lift, CELL_SIZE));
    let mut root = commands.spawn((Transform::default(), Visibility::default()));
    root.with_children(|parent| {
        for &(x, y) in &cells {
            let ground = heights.height_of(x, y) * CELL_SIZE + lift;
            let middle = cell_centre(heights.origin, x, y) + Vec3::Y * ground;
            let middle = bend.shift(middle, CELL_SIZE);
            let sides = [
                (long.clone(), Vec3::new(0.0, 0.0, -half)),
                (long.clone(), Vec3::new(0.0, 0.0, half)),
                (across.clone(), Vec3::new(-half, 0.0, 0.0)),
                (across.clone(), Vec3::new(half, 0.0, 0.0)),
            ];
            for (mesh, offset) in sides {
                parent.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(look.clone()),
                    Transform::from_translation(middle + offset),
                    NotShadowCaster,
                ));
            }
        }
    });
    let entity = root.id();
    commands.entity(*scene).add_child(entity);
    drawn.entity = Some(entity);
}

#[cfg(test)]
mod tests;
