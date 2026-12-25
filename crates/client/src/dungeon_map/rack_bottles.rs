//! Bottles on wine and spirit racks (tavern furniture plan PR 2) and vessels
//! on bar counters (PR 3): each the server last told of on one
//! (`common::Benches`) drawn in its own place (`furniture::bottle_spot`,
//! `bar_vessel_spot`; a spirit rack on a counter that much higher,
//! `lift_on`), with black outlines. Remembered like casks on
//! racks: in sepia where the sight mask says out of sight, in colour too where
//! it says in sight.

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::furniture::Held;

use super::herbs::HerbMaterials;
use super::sight_lines::SurfaceMaterial;
use super::trees::TreeMaterials;
use super::{CELL_SIZE, DungeonScene, Shown};
use crate::common::{Benches, CurrentDungeon, DrawOrigin, DrawnGround};

mod models;

pub(super) use models::BottleModels;
use models::RackBottleLook;

/// One bottle as drawn, to tell when it must be drawn again.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    /// The drawing origin it was placed from.
    origin: DrawOrigin,
    lit: bool,
    look: RackBottleLook,
    /// Where it is, in tenths of a unit.
    at: IVec3,
}

/// A rack or counter: its cell, and whether it stands on furniture.
type Rack = ((i64, i64), bool);

/// The bottles drawn now, by rack and place.
#[derive(Resource, Default)]
pub(super) struct DrawnBottles {
    bottles: HashMap<(Rack, usize), (Entity, Drawn)>,
    /// What was seen last time.
    looks: Option<u64>,
}

/// Draws the bottles again when what is seen, the racks, their bottles or
/// the ground change.
#[allow(clippy::too_many_arguments)]
pub(super) fn update_rack_bottles(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    (dungeon, shown, benches): (Res<CurrentDungeon>, Res<Shown>, Res<Benches>),
    heights: Res<DrawnGround>,
    (lit, sepia): (Res<HerbMaterials>, Res<TreeMaterials>),
    mut models: ResMut<BottleModels>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: ResMut<DrawnBottles>,
) {
    let unchanged = !dungeon.is_changed() && !heights.is_changed() && !benches.is_changed();
    if drawn.looks == Some(shown.looks) && unchanged {
        return;
    }
    drawn.looks = Some(shown.looks);
    let mut keep = HashMap::new();
    let level = &dungeon.level;
    let floor = benches.0.iter().map(|(&at, held)| ((at, false), held));
    let on_top = benches.2.iter().map(|(&at, held)| ((at, true), held));
    for ((at, on_top), held) in floor.chain(on_top) {
        let places = match held {
            Held::Bottles(bottles) => bottles.places(),
            Held::Bar(vessels) => vessels.places(),
            Held::Bench(_) | Held::Casks(_) | Held::Fire(_) | Held::Store(_) => continue,
        };
        let piece = match on_top {
            true => level.furniture_on_top_at(at.0, at.1),
            false => level.furniture_at(at.0, at.1),
        };
        let Some(piece) = piece else {
            continue;
        };
        if piece.at != at {
            continue;
        }
        let cells = || piece.cells();
        if !cells().any(|(x, y)| dungeon.remembered.is_seen(x, y)) {
            continue;
        }
        let in_sight =
            (shown.sight.as_ref()).is_some_and(|sight| cells().any(|(x, y)| sight.is_seen(x, y)));
        // Level at the highest ground under it, as furniture's tops are.
        let ground = (cells())
            .map(|(x, y)| heights.height_of(x, y) * CELL_SIZE)
            .fold(f32::MIN, f32::max);
        // A spirit rack on a counter stands higher than on a table.
        let under = level
            .furniture_at(at.0, at.1)
            .filter(|_| piece.furniture.stands_on_furniture());
        let ground = ground + under.map_or(0.0, super::furniture::lift_on);
        for (index, bottle) in places.iter().enumerate() {
            let Some(look) = bottle.as_ref().and_then(RackBottleLook::of) else {
                continue;
            };
            let half = look.size().0 / 2.0;
            let Some((spot, turn)) = spot(piece, heights.origin, index, half) else {
                continue;
            };
            let place = spot + Vec3::Y * ground;
            let now = Drawn {
                origin: heights.origin,
                lit: in_sight,
                look,
                at: (place * 10.0).round().as_ivec3(),
            };
            let key = ((at, on_top), index);
            if let Some((entity, was)) = drawn.bottles.remove(&key) {
                if was == now {
                    keep.insert(key, (entity, was));
                    continue;
                }
                commands.entity(entity).despawn();
            }
            let model = models.get(look, &mut meshes);
            let mut spawned = commands.spawn((
                Transform::from_translation(place).with_rotation(turn),
                Visibility::default(),
            ));
            spawned.with_children(|bottle| {
                let mut copy = |mesh: &Handle<Mesh>, material: &Handle<SurfaceMaterial>| {
                    bottle.spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        NotShadowCaster,
                    ));
                };
                copy(&model.memory, &sepia.memory);
                copy(&model.outline, &sepia.outline);
                if now.lit {
                    copy(&model.fill, &lit.fill);
                    copy(&model.outline, &lit.outline);
                }
            });
            let entity = spawned.id();
            commands.entity(*scene).add_child(entity);
            keep.insert(key, (entity, now));
        }
    }
    for (_, (entity, _)) in drawn.bottles.drain() {
        commands.entity(entity).despawn();
    }
    drawn.bottles = keep;
}

/// Where thing `index` on `piece` is and how it is turned: a rack's bottle
/// (`furniture::bottle_spot`), or a counter's vessel standing upright, its
/// middle `half` over its foot.
fn spot(
    piece: &shared::furniture::Piece,
    origin: DrawOrigin,
    index: usize,
    half: f32,
) -> Option<(Vec3, Quat)> {
    super::furniture::bottle_spot(piece, origin, index, half).or_else(|| {
        let foot = super::furniture::bar_vessel_spot(piece, origin, index)?;
        Some((foot + Vec3::Y * half, Quat::IDENTITY))
    })
}
