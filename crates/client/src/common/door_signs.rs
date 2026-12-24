//! The quest signs over doors as drawn: clicking one is clicking its door,
//! which can be too thin to hit when seen edge-on.

use bevy::prelude::*;

/// Each sign over a door in view, by its building: its foot, the way it faces
/// and how tall it is (`quests` keeps them, as last drawn).
#[derive(Resource, Default)]
pub struct DoorSigns(pub Vec<(u16, Transform)>);

/// How far to either side of its middle a sign catches a click, as a share of
/// its height.
const HALF_WIDTH: f32 = 0.35;

impl DoorSigns {
    /// The building whose sign the ray goes through, the nearest first: signs
    /// are drawn over everything, so nothing is in the way.
    pub fn hit(&self, ray: Ray3d) -> Option<u16> {
        let hits = self.0.iter().filter_map(|(building, sign)| {
            let facing = InfinitePlane3d::new(sign.back());
            let distance = ray.intersect_plane(sign.translation, facing)?;
            let from_foot = ray.get_point(distance) - sign.translation;
            let across = from_foot.dot(*sign.right()) / sign.scale.x;
            let up = from_foot.dot(*sign.up()) / sign.scale.y;
            let on_it = across.abs() <= HALF_WIDTH && (0.0..=1.0).contains(&up);
            on_it.then_some((distance, *building))
        });
        (hits.min_by(|a, b| a.0.total_cmp(&b.0))).map(|(_, building)| building)
    }
}

#[cfg(test)]
mod tests;
