//! Lines (ranged weapons plan PR 7): a net, lasso or harpoon in flight or
//! holding someone drawn with a thin rope back to whoever threw it, from
//! about their shoulder; going out from where it left, coming back to where
//! it is pulled in to.

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::protocol::ShotId;
use shared::ranged::{Ending, line_units};

use super::super::{CELL_SIZE, DungeonScene};
use super::draw::placed;
use super::held::{Creatures, over_ground, placed_on};
use crate::common::{DrawnGround, Shots};

/// How high the thrower's end is, in cells: about the shoulder.
const SHOULDER: f32 = 0.55;
/// The rope's thickness, in cells.
const THICKNESS: f32 = 0.025;
/// Rope brown.
const ROPE: Color = Color::srgb(0.45, 0.33, 0.2);

/// The lines drawn, by shot, and the mesh and material they share.
#[derive(Resource, Default)]
pub(crate) struct DrawnLines {
    lines: HashMap<ShotId, Entity>,
    looks: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
}

/// A rope from `a` to `b`: a unit cylinder stretched and turned.
fn rope_between(a: Vec3, b: Vec3) -> Transform {
    let way = b - a;
    let length = way.length().max(0.001);
    Transform::from_translation((a + b) / 2.0)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, way / length))
        .with_scale(Vec3::new(1.0, length, 1.0))
}

/// Puts each line where its ends are now, spawning and taking away ropes as
/// shots on lines come and go.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_lines(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    shots: Res<Shots>,
    ground: Res<DrawnGround>,
    time: Res<Time>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut drawn: ResMut<DrawnLines>,
    mut places: Query<&mut Transform>,
    creatures: Creatures,
) {
    if shots.is_empty() && drawn.lines.is_empty() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let (mesh, material) = drawn
        .looks
        .get_or_insert_with(|| {
            let radius = THICKNESS * CELL_SIZE / 2.0;
            let mesh = meshes.add(Cylinder::new(radius, 1.0));
            let material = materials.add(StandardMaterial {
                base_color: ROPE,
                perceptual_roughness: 1.0,
                ..default()
            });
            (mesh, material)
        })
        .clone();
    let shoulder = |at: Vec2| over_ground(&ground, at, SHOULDER);
    let cells = |spot: shared::spot::Spot| ground.origin.units((spot.x, spot.y));
    let flying = (shots.iter())
        .filter(|(_, shot)| line_units(&shot.item).is_some())
        .map(|(id, shot)| {
            let flight = &shot.flight;
            let thrower = if flight.ending == Ending::Back {
                flight.to
            } else {
                flight.from
            };
            let end = placed(shot, &ground, now).translation;
            (id, shoulder(cells(thrower)), end)
        });
    let held = (shots.held())
        .filter(|(_, held)| line_units(&held.item).is_some())
        .filter_map(|(id, held)| {
            let thrower = creatures.at(id.shooter, shots.own())?;
            let thrower = shoulder(ground.origin.cells(thrower.x, thrower.y));
            let end = placed_on(creatures.at(held.on, shots.own())?, &ground).translation;
            Some((id, thrower, end))
        });
    let mut keep = HashMap::with_capacity(drawn.lines.len());
    for (id, from, to) in flying.chain(held).collect::<Vec<_>>() {
        let place = rope_between(from, to);
        let entity = match drawn.lines.remove(id) {
            Some(entity) => entity,
            None => {
                let rope = (
                    place,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    NotShadowCaster,
                );
                let entity = commands.spawn(rope).id();
                commands.entity(*scene).add_child(entity);
                entity
            }
        };
        if let Ok(mut transform) = places.get_mut(entity) {
            *transform = place;
        }
        keep.insert(*id, entity);
    }
    for (_, gone) in drawn.lines.drain() {
        commands.entity(gone).despawn();
    }
    drawn.lines = keep;
}
