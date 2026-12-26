//! Standing the gates of the stretch of the Hall the player has round them,
//! with water running down in their openings (coloured by `visited`).

use bevy::prelude::*;
use shared::hall::{GateDesign, GatePlace, LEVEL_ROWS, LEVEL_TOP};
use shared::protocol::LevelKind;
use std::collections::BTreeMap;

use super::GateModel;
use super::detail::FrameMeshes;
use super::light::GATE_LIGHT_RADIUS;
use super::stone::{GateStone, GateStoneOf};
use super::visited::{GateWater, WaterMaterials};
use super::water::GateWaterMaterial;
use crate::common::{
    CurrentDungeon, CurrentWorld, DrawnGround, LightSource, MapPosition, Preferences,
    SmoothPosition,
};
use crate::dungeon_map::{CELL_SIZE, cell_centre};
use shared::wilderness::SCALE;

/// A gate standing: its frame, with its runes and water as children, and what
/// it was built as.
struct Standing {
    frame: Entity,
    gate: GatePlace,
    in_wilderness: bool,
}

/// The gates standing, by their cell as the client counts it, and the plain
/// stone their runes share (the frames' is `GateStone`),
/// and each design's frame.
#[derive(Resource, Default)]
pub(super) struct Gates {
    standing: BTreeMap<(i64, i64), Standing>,
    stone: Option<Handle<StandardMaterial>>,
    frames: FrameMeshes,
}

impl Gates {
    /// Each gate's frame, by its cell.
    pub(super) fn standing(&self) -> impl Iterator<Item = ((i64, i64), Entity)> {
        self.standing.iter().map(|(&cell, gate)| (cell, gate.frame))
    }

    /// Each gate's design and frame, by its cell, and the frames' meshes.
    pub(super) fn frames(
        &mut self,
    ) -> (
        impl Iterator<Item = ((i64, i64), GateDesign, Entity)>,
        &mut FrameMeshes,
    ) {
        let standing = self.standing.iter();
        let each = standing.map(|(&cell, stood)| (cell, stood.gate.design(), stood.frame));
        (each, &mut self.frames)
    }
}

/// When the stretch of the Hall changes, stands the gates on it and takes
/// away those off it, and any whose cell is another gate's now (the Hall
/// entered again elsewhere, its cells counted from there); anywhere else,
/// takes them all away.
pub(super) fn place_gates(
    dungeon: Res<CurrentDungeon>,
    world: Option<Res<CurrentWorld>>,
    mut gates: ResMut<Gates>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    (heights, stone_veined): (Res<DrawnGround>, Res<GateStone>),
    mut commands: Commands,
) {
    if !dungeon.is_changed() {
        return;
    }
    let in_wilderness = dungeon
        .info
        .as_ref()
        .is_some_and(|info| matches!(info.kind, LevelKind::Wilderness));
    let wanted: BTreeMap<(i64, i64), GatePlace> = match dungeon.info.as_ref() {
        Some(info) => match info.kind {
            LevelKind::Hall { origin } => {
                let (min_x, _, width, _) = info.bounds;
                (LEVEL_TOP..LEVEL_TOP + LEVEL_ROWS)
                    .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
                    .filter_map(|(x, y)| GatePlace::at(x + origin, y).map(|gate| ((x, y), gate)))
                    .collect()
            }
            LevelKind::Wilderness => {
                world.map_or_else(BTreeMap::new, |world| wilderness_gates(&world, info.bounds))
            }
            LevelKind::Poi(_) | LevelKind::Inn => BTreeMap::new(),
        },
        None => BTreeMap::new(),
    };
    gates.standing.retain(|cell, stood| {
        let stays = stood.in_wilderness == in_wilderness && wanted.get(cell) == Some(&stood.gate);
        if !stays {
            commands.entity(stood.frame).despawn();
        }
        stays
    });
    let stone = gates
        .stone
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                unlit: true,
                ..default()
            })
        })
        .clone();
    for (cell, gate) in wanted {
        if gates.standing.contains_key(&cell) {
            continue;
        }
        let design = gate.design();
        // Far off until `detail_gates` says otherwise.
        let mesh = gates.frames.of(design, false, &mut meshes);
        let runes = commands
            .spawn((
                Mesh3d(meshes.add(GateModel::runes(design, gate.code()).mesh(CELL_SIZE))),
                MeshMaterial3d(stone.clone()),
            ))
            .id();
        let sheet = commands
            .spawn((
                Mesh3d(meshes.add(GateModel::water(design, CELL_SIZE))),
                GateWater {
                    place: gate.number(),
                    on_planet: in_wilderness,
                },
            ))
            .id();
        // Raised onto its ground by `raise_gates`.
        let at = cell_centre(heights.origin, cell.0, cell.1);
        let frame = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(stone_veined.unlit()),
                GateStoneOf {
                    place: gate.number(),
                    lit: false,
                },
                Transform::from_translation(at),
                Visibility::Visible,
            ))
            .add_children(&[runes, sheet])
            .id();
        if in_wilderness {
            // A light round the gate, as on the world map: `dungeon_map` lights
            // the ground and tokens from any `LightSource` with a position.
            // The Hall has its own even light.
            let position = MapPosition {
                x: cell.0,
                y: cell.1,
            };
            commands.entity(frame).insert((
                position,
                SmoothPosition::from(position),
                LightSource {
                    radius: GATE_LIGHT_RADIUS,
                    colour: Color::WHITE,
                    darkvision: 0,
                },
            ));
        }
        let stood = Standing {
            frame,
            gate,
            in_wilderness,
        };
        gates.standing.insert(cell, stood);
    }
}

/// The World Gates standing in the wilderness's window, by their cell (the
/// middle cell of their world map point, in the window's frame), each built as
/// the Hall's gate it leads to.
fn wilderness_gates(
    world: &CurrentWorld,
    (min_x, min_y, width, height): (i64, i64, i64, i64),
) -> BTreeMap<(i64, i64), GatePlace> {
    let planet = world.surface.width() * SCALE;
    world
        .gates
        .iter()
        .filter_map(|gate| {
            let (x, y) = (gate.x * SCALE + SCALE / 2, gate.y * SCALE + SCALE / 2);
            let x = [-planet, 0, planet]
                .into_iter()
                .map(|turn| x + turn)
                .find(|x| (min_x..min_x + width).contains(x))?;
            (min_y..min_y + height)
                .contains(&y)
                .then(|| ((x, y), GatePlace::from_number(gate.place)))
        })
        .collect()
}

/// Runs the water down every gate's opening while gates stand in the Hall, by
/// sliding its pictures (the shader keeps the time: `water`); still elsewhere,
/// as on the world map, and under Reduce Motion.
pub(super) fn run_water(
    gates: Res<Gates>,
    (waters, preferences): (Res<WaterMaterials>, Res<Preferences>),
    mut materials: ResMut<Assets<GateWaterMaterial>>,
) {
    let running = !gates.standing.is_empty() && !preferences.graphics.reduce_motion;
    for handle in [&waters.blue, &waters.orange] {
        let stale = materials
            .get(handle)
            .is_some_and(|water| water.extension.running() != running);
        if stale && let Some(mut water) = materials.get_mut(handle) {
            water.extension.set_running(running);
        }
    }
}

/// Leaving the dungeon view: the gates go.
pub(super) fn remove_gates(mut gates: ResMut<Gates>, mut commands: Commands) {
    remove(&mut gates, &mut commands);
}

fn remove(gates: &mut Gates, commands: &mut Commands) {
    for (_, stood) in std::mem::take(&mut gates.standing) {
        commands.entity(stood.frame).despawn();
    }
}

#[cfg(test)]
mod tests;
