//! Laying a quad on each cell that glints, only when the level changes, and
//! keeping it on the bent Hall when that bends. The inn's door glints only
//! while in sight, checked only when sight changes.

use std::collections::BTreeMap;

use bevy::prelude::*;

use super::material::{MicaLooks, MicaMaterial};
use super::targets::{Glint, glinting};
use crate::common::{CurrentDungeon, DrawnGround, HallBend, Preferences};
use crate::dungeon_map::{CELL_SIZE, Shown};

/// How far above the floor, in cells, so it never flickers into it: over the
/// Hall's worn patches.
const ABOVE: f32 = 0.008;
/// How far into the room the door's glints lie, in cells: a closed door hides
/// most of its own cell's floor, so they straddle the threshold. The entrance
/// is in the south wall, so in is north.
const INSIDE_DOOR: f32 = -0.5;

/// The quads lying on the level shown, by cell.
#[derive(Resource, Default)]
pub(super) struct Glints {
    lying: BTreeMap<(i64, i64), (Entity, Glint)>,
}

/// When the level changes, lays a quad on each cell that glints and takes
/// away the rest; when the Hall bends or the ground moves, puts them back on
/// it.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_glints(
    dungeon: Res<CurrentDungeon>,
    bend: Res<HallBend>,
    ground: Res<DrawnGround>,
    preferences: Res<Preferences>,
    mut glints: ResMut<Glints>,
    mut looks: ResMut<MicaLooks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MicaMaterial>>,
    mut places: Query<&mut Transform>,
    mut commands: Commands,
) {
    if dungeon.is_changed() {
        let wanted = glinting(dungeon.info.as_ref());
        glints.lying.retain(|cell, (quad, glint)| {
            let stays = wanted.get(cell) == Some(glint);
            if !stays {
                commands.entity(*quad).despawn();
            }
            stays
        });
        let fresh: Vec<_> = wanted
            .into_iter()
            .filter(|(cell, _)| !glints.lying.contains_key(cell))
            .collect();
        if !fresh.is_empty() {
            let still = preferences.graphics.reduce_motion;
            let looks = looks.get_or_make(&mut meshes, &mut materials, still);
            for (cell, glint) in fresh {
                let material = match glint {
                    Glint::WayIn => looks.hall.clone(),
                    Glint::WayOut => looks.door.clone(),
                };
                let quad = commands
                    .spawn((
                        Mesh3d(looks.mesh.clone()),
                        MeshMaterial3d(material),
                        lying_at(cell, glint, &ground, &bend),
                        Visibility::Hidden,
                    ))
                    .id();
                glints.lying.insert(cell, (quad, glint));
            }
        }
    } else if !bend.is_changed() && !ground.is_changed() {
        return;
    }
    for (&cell, &(quad, glint)) in &glints.lying {
        if let Ok(mut place) = places.get_mut(quad) {
            place.set_if_neq(lying_at(cell, glint, &ground, &bend));
        }
    }
}

/// Where a quad lies on its cell (the door's over its threshold): flat on the
/// floor, with the Hall's bend and twist there (none elsewhere).
fn lying_at((x, y): (i64, i64), glint: Glint, ground: &DrawnGround, bend: &HallBend) -> Transform {
    let height = ground.drawn(x, y) + ABOVE;
    let inside = match glint {
        Glint::WayIn => 0.0,
        Glint::WayOut => INSIDE_DOOR,
    };
    let straight = Vec3::new(x as f32, height, y as f32 + inside) * CELL_SIZE;
    let flat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    Transform::from_translation(bend.shift(straight, CELL_SIZE))
        .with_rotation(bend.tilt(x as f32) * flat)
}

/// When sight changes or quads are laid: the Hall's always show, the door's
/// only while it is in sight.
pub(super) fn show_glints(
    shown: Res<Shown>,
    glints: Res<Glints>,
    mut shows: Query<&mut Visibility>,
) {
    if !shown.is_changed() && !glints.is_changed() {
        return;
    }
    for (&(x, y), &(quad, glint)) in &glints.lying {
        let seen = match glint {
            Glint::WayIn => true,
            Glint::WayOut => shown.sight.as_ref().is_some_and(|s| s.is_seen(x, y)),
        };
        if let Ok(mut visibility) = shows.get_mut(quad) {
            visibility.set_if_neq(if seen {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

/// Leaving the dungeon view: the quads go.
pub(super) fn remove_glints(mut glints: ResMut<Glints>, mut commands: Commands) {
    for (_, (quad, _)) in std::mem::take(&mut glints.lying) {
        commands.entity(quad).despawn();
    }
}
