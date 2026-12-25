//! How high flyers are drawn: `animation` lifts a flyer's root joint, so its
//! whole body is up there while its token stays on the ground.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::ModelAnchor;
use crate::common::Flies;

/// Reads how high each flyer's model is drawn now, for whatever is placed by
/// it or points at it.
#[derive(SystemParam)]
pub struct Aloft<'w, 's> {
    flying: Query<'w, 's, (), With<Flies>>,
    joints: Query<'w, 's, &'static Transform>,
}

impl Aloft<'_, '_> {
    /// How far off the ground the model on `anchor`, `owner`'s, is drawn, in
    /// its millimetres: 0 for anyone who doesn't fly.
    pub fn of(&self, owner: Entity, anchor: &ModelAnchor) -> f32 {
        if !self.flying.contains(owner) {
            return 0.0;
        }
        let rest = anchor.model().map(|model| model.0.rig.rest_local(0).y);
        let root = anchor.joints().first();
        let now = root.and_then(|&joint| self.joints.get(joint).ok());
        now.zip(rest)
            .map_or(0.0, |(now, rest)| now.translation.y - rest)
    }
}
