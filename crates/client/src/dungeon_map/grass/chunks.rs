//! Grass drawn in chunks of 16 × 16 cells: only those over the sight mask's
//! area (plus a margin), each built once and kept until what it grows from
//! changes (its cells, the plants by them, their ground, the drawing origin
//! or the setting). A few are built a frame, nearest the player first.

use std::cell::LazyCell;
use std::collections::{BTreeSet, HashMap};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::outdoor_ground::GroundMap;
use super::super::radiance_floors::MaskArea;
use super::super::{CELL_SIZE, DungeonScene};
use super::blades::{Blade, cell_blades};
use super::cells::{chunk_cells, fingerprint};
use super::clumps::clumps_of;
use super::land::chunk_land;
use super::material::GrassMaterial;
use super::mesh::blades_mesh;
use super::place::plant_cells;
use super::{CHUNK, GrassForce, GrassStats};
use crate::common::{
    CurrentDungeon, CurrentWorld, DrawOrigin, DrawnGround, Grass, MapPosition, Preferences,
    WorldReturn,
};
use crate::player::Player;

/// Cells past the mask's area grass is drawn to, so it is there before the
/// mask moves on.
const MARGIN: i64 = 4;

/// The most chunks built in a frame.
pub(super) const BUILDS_PER_FRAME: usize = 6;

/// A chunk of grass drawn under the scene.
#[derive(Component)]
pub(super) struct GrassChunk;

/// What every chunk is built for: the drawing origin, the setting and the
/// drawn ground (counted up each time it changes).
type MadeFor = (DrawOrigin, Grass, u64);

/// One chunk as drawn: its entity (none when it has no blades), what it was
/// built from and for, and its blades.
struct Drawn {
    entity: Option<Entity>,
    print: u64,
    made_for: MadeFor,
    blades: usize,
}

/// The chunks drawn now, and how many times the drawn ground has changed.
#[derive(Resource, Default)]
pub(super) struct Chunks {
    drawn: HashMap<(i64, i64), Drawn>,
    grounds: u64,
    /// Whether some were left for the next frame: they are looked at again
    /// then, even if nothing changes.
    left: bool,
}

impl Chunks {
    fn clear(&mut self, commands: &mut Commands) {
        self.left = false;
        for (_, drawn) in self.drawn.drain() {
            if let Some(entity) = drawn.entity {
                commands.entity(entity).despawn();
            }
        }
    }
}

/// The share of High's blades a setting draws.
fn keep_of(setting: Grass) -> f32 {
    match setting {
        Grass::Off => 0.0,
        Grass::Low => 0.5,
        Grass::High => 1.0,
    }
}

/// The chunks over the mask's area `min` to `max` (drawn world `x` and `z`)
/// with the margin, within the level's `bounds`.
fn wanted_chunks(
    (min, max): (Vec2, Vec2),
    origin: DrawOrigin,
    (min_x, min_y, width, height): (i64, i64, i64, i64),
) -> Vec<(i64, i64)> {
    let cell = |at: f32, from: i64| from + (at / CELL_SIZE).round() as i64;
    let low_x = (cell(min.x, origin.x) - MARGIN).max(min_x);
    let low_y = (cell(min.y, origin.y) - MARGIN).max(min_y);
    let high_x = (cell(max.x, origin.x) + MARGIN).min(min_x + width - 1);
    let high_y = (cell(max.y, origin.y) + MARGIN).min(min_y + height - 1);
    if low_x > high_x || low_y > high_y {
        return Vec::new();
    }
    let mut wanted = Vec::new();
    for cy in low_y.div_euclid(CHUNK)..=high_y.div_euclid(CHUNK) {
        for cx in low_x.div_euclid(CHUNK)..=high_x.div_euclid(CHUNK) {
            wanted.push((cx, cy));
        }
    }
    wanted
}

/// Keeps this frame's builds of `waiting`, the nearest by `far`: whether any
/// were left out.
pub(super) fn keep_nearest<T>(waiting: &mut Vec<T>, far: impl Fn(&T) -> i64) -> bool {
    waiting.sort_by_key(far);
    let left = waiting.len() > BUILDS_PER_FRAME;
    waiting.truncate(BUILDS_PER_FRAME);
    left
}

/// Keeps the chunks over the mask's area drawn, building a few a frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn update_chunks(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    (preferences, force): (Res<Preferences>, Res<GrassForce>),
    (dungeon, ground, ground_map): (Res<CurrentDungeon>, Res<DrawnGround>, Res<GroundMap>),
    (area, world, place): (Res<MaskArea>, Option<Res<CurrentWorld>>, Res<WorldReturn>),
    material: Res<GrassMaterial>,
    player: Single<&MapPosition, With<Player>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut chunks, mut stats): (ResMut<Chunks>, ResMut<GrassStats>),
) {
    let setting = force.0.unwrap_or(preferences.graphics.grass);
    let keep = keep_of(setting);
    let (Some(world), Some(area)) = (world, area.0) else {
        return;
    };
    if keep <= 0.0 {
        if !chunks.drawn.is_empty() {
            chunks.clear(&mut commands);
            *stats = GrassStats::default();
        }
        return;
    }
    if ground.is_changed() {
        chunks.grounds += 1;
    }
    let made_for = (ground.origin, setting, chunks.grounds);
    let wanted = wanted_chunks(area, ground.origin, dungeon.level.bounds());
    let wanted_set: BTreeSet<(i64, i64)> = wanted.iter().copied().collect();
    let gone: Vec<(i64, i64)> = (chunks.drawn.keys().copied())
        .filter(|chunk| !wanted_set.contains(chunk))
        .collect();
    for chunk in gone {
        if let Some(Drawn {
            entity: Some(entity),
            ..
        }) = chunks.drawn.remove(&chunk)
        {
            commands.entity(entity).despawn();
        }
    }
    let looked_again = dungeon.is_changed() || ground_map.is_changed() || chunks.left;
    // Gathered only once a chunk needs looking at.
    let plants = LazyCell::new(|| plant_cells(&dungeon.level));
    let mut to_build = Vec::new();
    for chunk in wanted {
        let known = (chunks.drawn.get(&chunk))
            .filter(|drawn| drawn.made_for == made_for)
            .map(|drawn| drawn.print);
        if known.is_some() && !looked_again {
            continue;
        }
        let land = chunk_land(&world, &dungeon, place.0, chunk);
        let cells = chunk_cells(&dungeon, &ground_map, land, chunk);
        let print = fingerprint(&cells, &plants, chunk);
        if known == Some(print) {
            continue;
        }
        let middle = (chunk.0 * CHUNK + CHUNK / 2, chunk.1 * CHUNK + CHUNK / 2);
        let far = (middle.0 - player.x).abs().max((middle.1 - player.y).abs());
        to_build.push((far, chunk, cells, print));
    }
    chunks.left = keep_nearest(&mut to_build, |(far, ..)| *far);
    for (_, chunk, cells, print) in to_build {
        let mut blades: Vec<Blade> = Vec::new();
        for (at, grass) in cells {
            cell_blades(at, grass, keep, &plants, clumps_of, &mut blades);
        }
        let old = chunks.drawn.remove(&chunk).and_then(|drawn| drawn.entity);
        if let Some(entity) = old {
            commands.entity(entity).despawn();
        }
        let entity = (!blades.is_empty()).then(|| {
            let entity = commands
                .spawn((
                    GrassChunk,
                    Mesh3d(meshes.add(blades_mesh(&blades, &ground))),
                    MeshMaterial3d(material.0.clone()),
                    NotShadowCaster,
                    Transform::IDENTITY,
                    Visibility::Inherited,
                ))
                .id();
            commands.entity(*scene).add_child(entity);
            entity
        });
        chunks.drawn.insert(
            chunk,
            Drawn {
                entity,
                print,
                made_for,
                blades: blades.len(),
            },
        );
    }
    let drawn = chunks.drawn.values();
    let counted = GrassStats {
        chunks: drawn.clone().filter(|drawn| drawn.entity.is_some()).count(),
        blades: drawn.map(|drawn| drawn.blades).sum(),
    };
    stats.set_if_neq(counted);
}
