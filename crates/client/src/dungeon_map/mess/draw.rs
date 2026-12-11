//! Each mark drawn as its decal on the ground at its cell, all spawned again
//! whenever the marks or the drawn ground change.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::herbs::HerbMaterials;
use super::super::{CELL_SIZE, DungeonScene};
use super::look::mess_shell;
use super::news::InnMess;
use crate::common::DrawnGround;

/// Lifted this far over the floor, in cells, so it doesn't flicker with it.
const LIFT: f32 = 0.025;

/// The decals drawn.
#[derive(Component)]
pub(crate) struct MessDecal;

pub(crate) fn draw_mess(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    mut mess: ResMut<InnMess>,
    ground: Res<DrawnGround>,
    materials: Res<HerbMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Query<Entity, With<MessDecal>>,
) {
    if !mess.changed && !ground.is_changed() {
        return;
    }
    mess.changed = false;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    for mark in &mess.marks {
        let shell = mess_shell(mark);
        if shell.is_empty() {
            continue;
        }
        let Vec2 { x, y } = ground.origin.cell(mark.at.0, mark.at.1);
        let height = ground.height_at(x, y) + LIFT;
        let entity = commands
            .spawn((
                MessDecal,
                Mesh3d(meshes.add(shell.fill())),
                MeshMaterial3d(materials.fill.clone()),
                Transform::from_translation(Vec3::new(x, height, y) * CELL_SIZE)
                    .with_scale(Vec3::splat(CELL_SIZE)),
                NotShadowCaster,
            ))
            .id();
        commands.entity(*scene).add_child(entity);
    }
}
