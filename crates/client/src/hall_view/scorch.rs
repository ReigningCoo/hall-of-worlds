//! Burn marks on the ground round a broken gate on a planet (endgame; owner),
//! fading as it recovers. None in the Hall: only the planet's side is burnt.

use bevy::prelude::*;
use std::collections::BTreeMap;

use super::looks::BrokenLooks;
use super::place::Gates;
use super::stone::GateStoneOf;
use crate::common::{GroundShade, LightSource};
use crate::dungeon_map::CELL_SIZE;

/// How far the marks reach from the gate, in cells.
const REACH: f32 = 2.4;
/// How many steps they fade in: each lays them on the ground again.
const STEPS: f32 = 8.0;

/// The burn marks round one gate's frame.
#[derive(Component)]
pub(super) struct Scorch(Entity);

/// A gate on a planet: one with a light of its own.
type OnPlanet = (With<LightSource>, Without<Scorch>);

/// Lays marks round gates that are burnt, fades them, and takes them away.
pub(super) fn scorch_ground(
    time: Res<Time>,
    gates: Res<Gates>,
    looks: Res<BrokenLooks>,
    frames: Query<(&GateStoneOf, &Transform), OnPlanet>,
    mut lying: Query<(Entity, &Scorch, &mut GroundShade, &mut Transform)>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_wrapped();
    let mut wanted: BTreeMap<Entity, (Transform, f32)> = gates
        .standing()
        .values()
        .filter_map(|&frame| {
            let (stone, place) = frames.get(frame).ok()?;
            let burn = looks.get(stone.place)?.burn.at(now);
            let dark = (burn * STEPS).round() / STEPS;
            (dark > 0.0).then_some((frame, (*place, dark)))
        })
        .collect();
    let marks = |dark| GroundShade::Burn {
        reach: REACH * CELL_SIZE,
        dark,
    };
    for (entity, scorch, mut shade, mut place) in &mut lying {
        if let Some((at, dark)) = wanted.remove(&scorch.0) {
            shade.set_if_neq(marks(dark));
            place.set_if_neq(at);
        } else {
            commands.entity(entity).despawn();
        }
    }
    for (frame, (at, dark)) in wanted {
        commands.spawn((Scorch(frame), marks(dark), at));
    }
}

/// Leaving the dungeon view: the marks go with the gates.
pub(super) fn remove_scorch(lying: Query<Entity, With<Scorch>>, mut commands: Commands) {
    for entity in &lying {
        commands.entity(entity).despawn();
    }
}
