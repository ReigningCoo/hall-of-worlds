//! A bag gone from the ground (emptied, or taken up whole) shrinks into it
//! over `common::VANISH_SECONDS` rather than disappearing (combat feedback
//! plan PR 6), then goes.

use bevy::prelude::*;

use crate::common::{Token, Vanishing};

/// Shrinks each vanishing bag, and despawns it once gone (bodies, which
/// are tokens, vanish by `view3d` and `butcher`).
pub(super) fn vanish_bags(
    time: Res<Time>,
    mut going: Query<(Entity, &Vanishing, &mut Transform), Without<Token>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs();
    for (entity, vanishing, mut transform) in &mut going {
        match vanishing.left(now) {
            Some(left) => transform.scale = Vec3::splat(left),
            None => commands.entity(entity).despawn(),
        }
    }
}
