//! Known traps on the map (traps plan PR 7, `traps::KnownTraps`): a hidden
//! one as a flat red overlay on its cell (a sign by kind once identified),
//! a door's or chest's as a red frame round it, one that can be seen
//! (caltrops, an open pit) as itself, found safeties (levers, holes,
//! heat catches, locks) and puzzle parts (levers, wheels, floor stones, On
//! or Off) as models. Remembered like decor: in sepia once
//! seen, in colour too while in sight; models with black outlines.

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::decor::{DecorMeshes, turn_of};
use super::ground_hit::Ground;
use super::herbs::HerbMaterials;
use super::sight_lines::SurfaceMaterial;
use super::trees::TreeMaterials;
use super::{DungeonScene, Shown};
use crate::common::{CurrentDungeon, DrawnGround};
use crate::traps::KnownTraps;

mod look;
pub(super) mod names;
mod overlay;
mod part_model;
pub(super) mod picking;
mod place;
mod safety_model;
mod sprung;

use look::TrapLook;
use place::Key;

pub(super) struct TrapMapPlugin;

impl Plugin for TrapMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TrapModels>()
            .init_resource::<DrawnTraps>()
            .add_systems(
                Update,
                update_traps
                    .after(crate::player::PlayerSystems::Travel)
                    // Before `remembered_models`, which follows it.
                    .before(super::hide_unseen_tokens)
                    .run_if(in_state(crate::common::GameView::Dungeon)),
            );
    }
}

/// Models built so far, by look.
#[derive(Resource, Default)]
struct TrapModels(HashMap<TrapLook, DecorMeshes>);

/// What is drawn now, and what it was drawn from.
#[derive(Resource, Default)]
struct DrawnTraps {
    drawn: HashMap<Key, (Entity, Drawn)>,
    looks: Option<u64>,
}

/// One model as drawn, to tell when it must be drawn again.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    lit: bool,
    look: TrapLook,
    /// Where it is, in tenths of a unit.
    at: IVec3,
    turn: IVec4,
}

/// Draws the known traps again when they, what is seen, the level or the
/// ground change.
#[allow(clippy::too_many_arguments)]
fn update_traps(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    (dungeon, shown, heights, known): (
        Res<CurrentDungeon>,
        Res<Shown>,
        Res<DrawnGround>,
        Res<KnownTraps>,
    ),
    (lit, sepia): (Res<HerbMaterials>, Res<TreeMaterials>),
    mut models: ResMut<TrapModels>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: ResMut<DrawnTraps>,
) {
    let unchanged = !dungeon.is_changed() && !heights.is_changed() && !known.is_changed();
    if drawn.looks == Some(shown.looks) && unchanged {
        return;
    }
    drawn.looks = Some(shown.looks);
    let mut keep = HashMap::new();
    for want in place::wanted((&known.0, &known.1), &dungeon.level, Ground(Some(&heights))) {
        if !want
            .cells
            .iter()
            .any(|&(x, y)| dungeon.remembered.is_seen(x, y))
        {
            continue;
        }
        let in_sight = (shown.sight.as_ref())
            .is_some_and(|sight| want.cells.iter().any(|&(x, y)| sight.is_seen(x, y)));
        let now = Drawn {
            lit: in_sight,
            look: want.look,
            at: (want.place.translation * 10.0).round().as_ivec3(),
            turn: turn_of(want.place.rotation),
        };
        if let Some((entity, was)) = drawn.drawn.remove(&want.key) {
            if was == now {
                keep.insert(want.key, (entity, was));
                continue;
            }
            commands.entity(entity).despawn();
        }
        let model = (models.0)
            .entry(want.look)
            .or_insert_with(|| want.look.build().build(&mut meshes, want.look.thin()))
            .clone();
        let outlined = want.look.thin() > 0.0;
        let mut spawned = commands.spawn((want.place, Visibility::default()));
        spawned.with_children(|piece| {
            let mut copy = |mesh: &Handle<Mesh>, material: &Handle<SurfaceMaterial>| {
                piece.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    NotShadowCaster,
                ));
            };
            copy(&model.memory, sepia.memory_on(&dungeon, &want.cells));
            if outlined {
                copy(&model.outline, &sepia.outline);
            }
            if now.lit {
                copy(&model.fill, &lit.fill);
                if outlined {
                    copy(&model.outline, &lit.outline);
                }
            }
        });
        let entity = spawned.id();
        commands.entity(*scene).add_child(entity);
        keep.insert(want.key, (entity, now));
    }
    for (_, (entity, _)) in drawn.drawn.drain() {
        commands.entity(entity).despawn();
    }
    drawn.drawn = keep;
}
