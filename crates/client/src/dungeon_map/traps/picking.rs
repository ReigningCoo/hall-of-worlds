//! A click (or tap) on a known safety's model: taken as a box round it,
//! unless a solid wall or the ground is nearer. `click.rs` sends
//! `traps::SafetyClicked` for it.

use bevy::prelude::*;
use shared::dungeon::{Level, Sight};
use shared::trap::KnownTrap;

use super::super::CELL_SIZE;
use super::super::bench_picking::into_box;
use super::super::ground_hit::Ground;
use super::super::mesh::WallFace;
use super::super::picking::hits_face;
use super::look::SafetyLook;
use super::place::safety_place;
use super::safety_model::WALL_HEIGHT;

const C: f32 = CELL_SIZE;

/// The cell of the remembered safety the ray reaches first, if nothing
/// solid is in the way.
pub(in crate::dungeon_map) fn safety_clicked(
    ray: Ray3d,
    (known, level, seen): (&[KnownTrap], &Level, &Sight),
    solid_faces: &[WallFace],
    ground: Ground,
) -> Option<(i64, i64)> {
    let floor = (ground.hit(ray)).map_or(f32::INFINITY, |(distance, _, _)| distance);
    let (distance, cell) = (known.iter())
        .filter_map(|trap| {
            let safety = trap.safety?;
            let (x, y) = trap.at.cell();
            let (look, cells, place) =
                safety_place(safety, (i64::from(x), i64::from(y)), level, ground)?;
            if !cells.iter().any(|&(x, y)| seen.is_seen(x, y)) {
                return None;
            }
            let (low, high) = local_box(look);
            let (a, b) = (place.transform_point(low), place.transform_point(high));
            let distance = into_box(ray, a.min(b), a.max(b))?;
            Some((distance, cells[0]))
        })
        .filter(|&(distance, _)| distance <= floor + C * 0.1)
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let direction = *ray.direction;
    let blocked = (solid_faces.iter())
        .any(|face| hits_face(ray.origin, direction, face).is_some_and(|d| d < distance));
    (!blocked).then_some(cell)
}

/// The box a safety's model is picked by, in its own frame: a little larger
/// than the model, to be easy to hit with a finger.
fn local_box(look: SafetyLook) -> (Vec3, Vec3) {
    match look {
        SafetyLook::Lock => (
            Vec3::new(0.14, 0.0, 0.14) * C,
            Vec3::new(0.38, 0.22, 0.38) * C,
        ),
        _ => (
            Vec3::new(-0.15 * C, WALL_HEIGHT - 0.15 * C, 0.0),
            Vec3::new(0.15 * C, WALL_HEIGHT + 0.22 * C, 0.22 * C),
        ),
    }
}
