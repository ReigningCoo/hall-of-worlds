//! What a place's walls, buildings, fences and furniture throw their shadows
//! from (shadows plan PR 3): one shadow-only mesh for the player's own floor
//! and one for each storey over it, built from the level (`mesh::Casting`), so
//! shadows stay put as the camera turns and walls are cut down. Made again
//! only when the level, or what stands on what is remembered, changes.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;

use super::super::daylight::open_air;
use super::super::mesh::Casting;
use super::super::other_floors::{casting_place, floor_above, own_stack, storeys_above};
use super::super::walls::Above;
use super::super::{DungeonScene, Shown};
use super::CasterMaterial;
use crate::common::{CurrentDungeon, DrawnGround, OtherFloorLooks, OtherLevels};

/// The casters there are now, the player's own floor's first, and what they
/// were built for.
#[derive(Default)]
pub(super) struct Standing {
    floors: Vec<(Entity, Handle<Mesh>)>,
    /// The cells that stand on each floor.
    cells: Vec<Vec<(i64, i64)>>,
    looks: u64,
}

/// Builds the casters again when they would differ.
#[allow(clippy::too_many_arguments)]
pub(super) fn stand_casters(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    (dungeon, others, shown): (Res<CurrentDungeon>, Res<OtherLevels>, Res<Shown>),
    (heights, looks): (Res<DrawnGround>, Res<OtherFloorLooks>),
    material: Res<CasterMaterial>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standing: Local<Standing>,
) {
    let changed =
        dungeon.is_changed() || others.is_changed() || heights.is_changed() || looks.is_changed();
    if !changed && standing.looks == shown.looks {
        return;
    }
    standing.looks = shown.looks;
    let floors = casting_floors(&dungeon, &others, &heights, looks.storey);
    // What is remembered grows with every step, but seldom by anything that
    // stands.
    let cells: Vec<_> = floors.iter().map(|(floor, _)| floor.cells()).collect();
    if !changed && standing.cells == cells {
        return;
    }
    let built = (floors.iter().zip(&cells))
        .filter_map(|((floor, place), cells)| Some((floor.build(cells)?, *place)));
    let mut count = 0;
    for (mesh, place) in built {
        if let Some((entity, handle)) = standing.floors.get(count) {
            // In place, so the shadows never blink.
            if let Some(mut stored) = meshes.get_mut(handle) {
                *stored = mesh;
            }
            commands.entity(*entity).insert(place);
        } else {
            let handle = meshes.add(mesh);
            // Its bounds would go stale as its mesh is replaced.
            let caster = (material.casting(&handle), NoFrustumCulling, place);
            let entity = commands.spawn((caster, ChildOf(*scene))).id();
            standing.floors.push((entity, handle));
        }
        count += 1;
    }
    for (entity, _) in standing.floors.drain(count..) {
        commands.entity(entity).despawn();
    }
    standing.cells = cells;
}

/// The player's own floor and each storey over it the client has, and where
/// each stands. None in caves, whose open cells are holes in their roofs.
fn casting_floors<'a>(
    dungeon: &'a CurrentDungeon,
    others: &'a OtherLevels,
    heights: &'a DrawnGround,
    storey: f32,
) -> Vec<(Casting<'a>, Transform)> {
    let Some(info) = &dungeon.info else {
        return Vec::new();
    };
    let natural = info.kind.poi().is_some_and(|kind| kind.natural_walls());
    if natural && !info.building {
        return Vec::new();
    }
    let open_air = open_air(dungeon);
    let casting = |floor: &'a CurrentDungeon, above: Above<'a>, own: bool| Casting {
        level: &floor.level,
        remembered: &floor.remembered,
        buildings: &floor.buildings,
        fields: &floor.fields,
        walls: &floor.walls,
        above,
        open_air,
        heights: own.then_some(heights),
    };
    let (_, above) = own_stack(Some(info), others);
    let own = (casting(dungeon, above, true), Transform::default());
    let over = storeys_above(info).into_iter().filter_map(|(index, up)| {
        let floor = others.level(index)?;
        let above = floor_above(info, index, others);
        Some((casting(floor, above, false), casting_place(up, storey)))
    });
    std::iter::once(own).chain(over).collect()
}

#[cfg(test)]
mod tests;
