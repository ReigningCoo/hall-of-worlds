//! The patches under what stands still: everything spawned with a
//! `common::GroundShade`, and furniture in sight. Each thing's piece is kept,
//! so walking on only lays the patches of what comes into sight.

use std::collections::HashMap;

use bevy::camera::primitives::MeshAabb;
use bevy::prelude::*;

use super::super::{CELL_SIZE, Shown};
use super::drape::{Corner, Land, drape};
use super::mesh::{ShadePart, show};
use super::patch::patches_of;
use super::under_furniture::furniture_patches;
use crate::common::{CurrentDungeon, DrawnGround, GroundShade, HallBend};

/// Each thing's corners, the box round each mesh gone by, and what was seen
/// last time.
#[derive(Resource, Default)]
pub(super) struct StillShades {
    things: HashMap<Entity, Vec<Corner>>,
    boxes: HashMap<AssetId<Mesh>, (Vec3, Vec3)>,
    looks: Option<u64>,
}

/// Newly shaded, or moved.
type Moved = Or<(Changed<GroundShade>, Changed<Transform>)>;

/// Lays the patches of things that came or changed, and builds the mesh again
/// when any did, or what is seen, the cells or the ground changed.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_still_shades(
    (dungeon, shown): (Res<CurrentDungeon>, Res<Shown>),
    (ground, bend): (Res<DrawnGround>, Res<HallBend>),
    things: Query<(Entity, &GroundShade, &Transform), Without<ShadePart<false>>>,
    moved: Query<Entity, (With<GroundShade>, Moved)>,
    mut gone: RemovedComponents<GroundShade>,
    part: Single<(&Mesh3d, &mut Visibility), With<ShadePart<false>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut still: ResMut<StillShades>,
) {
    let land = Land {
        dungeon: &dungeon,
        ground: &ground,
        bend: &bend,
    };
    let still = &mut *still;
    let mut stale = still.looks != Some(shown.looks);
    still.looks = Some(shown.looks);
    for entity in gone.read() {
        stale |= still.things.remove(&entity).is_some();
    }
    // Cells coming in may give ground to patches laid before them.
    let all = dungeon.is_changed() || ground.is_changed() || bend.is_changed();
    let lay: Vec<Entity> = if all {
        still.things.clear();
        stale = true;
        things.iter().map(|(entity, ..)| entity).collect()
    } else {
        moved.iter().collect()
    };
    for (entity, shade, place) in things.iter_many(lay).flatten() {
        let round = match shade {
            GroundShade::Leaves(mesh) | GroundShade::Block(mesh) => {
                box_round(&mut still.boxes, &meshes, mesh)
            }
            _ => (Vec3::ZERO, Vec3::ZERO),
        };
        // Where it stands before the Hall's bend.
        let place = place.with_translation(bend.unshift(place.translation, CELL_SIZE));
        let mut corners = Vec::new();
        for patch in patches_of(shade, &place, round) {
            drape(&patch, &land, &mut corners);
        }
        still.things.insert(entity, corners);
        stale = true;
    }
    if !stale {
        return;
    }
    let mut corners: Vec<Corner> = still.things.values().flatten().copied().collect();
    for patch in furniture_patches(&dungeon, &shown, &ground) {
        drape(&patch, &land, &mut corners);
    }
    show(part.into_inner(), &mut meshes, &corners);
}

/// The corners of the box round a mesh, kept from the first time.
fn box_round(
    boxes: &mut HashMap<AssetId<Mesh>, (Vec3, Vec3)>,
    meshes: &Assets<Mesh>,
    mesh: &Handle<Mesh>,
) -> (Vec3, Vec3) {
    *boxes.entry(mesh.id()).or_insert_with(|| {
        let round = meshes.get(mesh).and_then(|mesh| mesh.get_aabb());
        round.map_or((Vec3::ZERO, Vec3::ZERO), |round| {
            (round.min().into(), round.max().into())
        })
    })
}
