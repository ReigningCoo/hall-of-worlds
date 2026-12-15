//! Someone in sight dying (`ServerMessage::EntityGone { died: true }`): their
//! token is let go rather than despawned (combat feedback plan PR 6). It is
//! no longer anyone this module knows, loses its base and everything that
//! made it someone, and keeps its model and place as `common::Fallen`, for
//! `butcher` to lay down and keep as the body the server tells of.

use bevy::prelude::*;
use shared::id::Id;

use super::boss_look::SeenBoss;
use super::moving::Goal;
use crate::common::{
    Clickable, Fallen, Flies, HoverName, LightSource, Occupied, Other, Sneaks, StaffMark, Token,
    TokenGlow,
};

/// Lets this token fall: everything it was as someone taken off, its base
/// hidden, `Fallen` since `now` (the app's seconds).
pub(super) fn let_fall(commands: &mut Commands, entity: Entity, id: Id, now: f32) {
    commands
        .entity(entity)
        .remove::<(
            Other,
            Goal,
            Clickable,
            Occupied,
            HoverName,
            LightSource,
            Sneaks,
            Flies,
        )>()
        .remove::<(StaffMark, SeenBoss, TokenGlow)>()
        .insert(Fallen { id, since: now })
        .queue(|mut held: EntityWorldMut| {
            if let Some(mut token) = held.get_mut::<Token>() {
                token.no_base = true;
            }
        });
}
