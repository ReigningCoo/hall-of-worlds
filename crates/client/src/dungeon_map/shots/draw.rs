//! Each shot flying put where it is now: point first along its heading at
//! the height it left at, a thrown thing (anything not ammunition) turning
//! end over end, dropping to the ground over the last part of a flight that
//! ends on the floor; a net or lasso holding someone lying over them
//! (`held.rs`). Spawned and taken away as shots come and go.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::facing::TURN;
use shared::protocol::ShotId;
use shared::ranged::Ending;
use shared::spot::{CELL_SPAN, Spot};

use super::super::herbs::HerbMaterials;
use super::super::{CELL_SIZE, DungeonScene};
use super::held::{Creatures, placed_on};
use super::models::ShotModels;
use crate::common::{DrawnGround, InFlight, Shots};

/// How high a shot flies over the ground it left from, in cells: about the
/// shoulder.
const HEIGHT: f32 = 0.55;
/// The last share of a flight ending on the floor, over which it drops.
const DROP: f32 = 0.25;
/// Turns a second of a thrown thing in flight.
const SPIN: f32 = 2.5;

/// The shots drawn, by id.
#[derive(Resource, Default)]
pub(crate) struct DrawnShots(HashMap<ShotId, Entity>);

/// `spot`'s place on the drawn ground, in world units.
pub(super) fn ground_at(ground: &DrawnGround, spot: Spot) -> Vec3 {
    let span = CELL_SPAN as f32;
    let (x, y) = (spot.x as f32 / span, spot.y as f32 / span);
    Vec3::new(x, ground.drawn_between(x, y), y) * CELL_SIZE
}

/// Where a shot is drawn `now`, and how it is turned.
pub(super) fn placed(shot: &InFlight, ground: &DrawnGround, now: f64) -> Transform {
    let flight = &shot.flight;
    let share = shot.share(now);
    let below = ground_at(ground, shot.at(now));
    let high = ground_at(ground, flight.from).y + HEIGHT * CELL_SIZE;
    let dropped = match flight.ending {
        Ending::Floor if share > 1.0 - DROP => ((share - (1.0 - DROP)) / DROP).powi(2),
        _ => 0.0,
    };
    let lowest = below.y + 0.05 * CELL_SIZE;
    let y = high + (lowest - high) * dropped;
    let angle = f32::from(flight.heading.0) / TURN as f32 * TAU;
    let ahead = Vec3::new(angle.cos(), 0.0, angle.sin());
    let mut turned = Quat::from_rotation_arc(Vec3::Y, ahead);
    if shot.item.ammo().is_none() {
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let spun = ((now - shot.left) as f32 * SPIN * TAU) % TAU;
        turned = Quat::from_axis_angle(side, spun) * turned;
    } else if dropped > 0.0 {
        // Its point dips as it falls.
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        turned = Quat::from_axis_angle(side, dropped * 0.6) * turned;
    }
    Transform::from_xyz(below.x, y, below.z).with_rotation(turned)
}

/// Puts each shot where it is now, spawning and taking away models as shots
/// come and go.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_shots(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    shots: Res<Shots>,
    ground: Res<DrawnGround>,
    time: Res<Time>,
    materials: Res<HerbMaterials>,
    (mut models, mut meshes): (ResMut<ShotModels>, ResMut<Assets<Mesh>>),
    mut drawn: ResMut<DrawnShots>,
    mut places: Query<&mut Transform>,
    creatures: Creatures,
) {
    if shots.is_empty() && drawn.0.is_empty() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let mut keep = HashMap::with_capacity(drawn.0.len());
    let flying = (shots.iter()).map(|(id, shot)| (id, &shot.item, placed(shot, &ground, now)));
    let held = (shots.held()).filter_map(|(id, held)| {
        let at = creatures.at(held.on)?;
        Some((id, &held.item, placed_on(at, &ground)))
    });
    for (id, item, place) in flying.chain(held) {
        let entity = match drawn.0.remove(id) {
            Some(entity) => entity,
            None => {
                let Some(model) = models.get(item, &mut meshes) else {
                    continue;
                };
                let mut spawned = commands.spawn((place, Visibility::default()));
                spawned.with_children(|shot| {
                    for (mesh, material) in [
                        (&model.fill, &materials.fill),
                        (&model.outline, &materials.outline),
                    ] {
                        shot.spawn((
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(material.clone()),
                            NotShadowCaster,
                        ));
                    }
                });
                let entity = spawned.id();
                commands.entity(*scene).add_child(entity);
                entity
            }
        };
        if let Ok(mut transform) = places.get_mut(entity) {
            *transform = place;
        }
        keep.insert(*id, entity);
    }
    for (_, gone) in drawn.0.drain() {
        commands.entity(gone).despawn();
    }
    drawn.0 = keep;
}
