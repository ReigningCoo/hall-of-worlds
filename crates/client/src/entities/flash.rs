//! Tokens flash red when what they stand for is harmed: the player's own,
//! their target struck by them, or anyone else in sight (`ServerMessage::Harmed`),
//! marked when the hit was a critical.

use bevy::prelude::*;
use shared::combat::Struck;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::Points;

use super::Others;
use crate::common::Fallen;
use crate::connection::FromServer;
use crate::player::Player;
use crate::view3d::TokenFlash;

/// Whose token flashes for a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Harmed {
    /// The player.
    Player,
    /// Someone else in sight.
    Other(Id),
}

/// Who a message says was harmed, if anyone, and where a blow struck them
/// (`None` for a spell). A blow that did no harm (stopped by armour) doesn't count.
pub(super) fn harmed(message: &ServerMessage) -> Option<(Harmed, Option<Struck>)> {
    match message {
        ServerMessage::AbilityLanded {
            target,
            landed: Landed::Hit { harm, struck, .. },
            ..
        } if *harm != Points::ZERO => Some((
            match target {
                // Aimed at the player.
                None => Harmed::Player,
                Some(id) => Harmed::Other(*id),
            },
            *struck,
        )),
        ServerMessage::Harmed { id, struck, .. } => Some((Harmed::Other(*id), *struck)),
        _ => None,
    }
}

/// Whether a message tells of a critical hit.
pub(super) fn was_critical(message: &ServerMessage) -> bool {
    matches!(
        message,
        ServerMessage::AbilityLanded {
            landed: Landed::Hit { critical: true, .. },
            ..
        } | ServerMessage::Harmed { critical: true, .. }
    )
}

/// Starts a flash on the token of anyone harmed, on the place struck.
pub(super) fn flash_harmed(
    mut from_server: MessageReader<FromServer>,
    (others, fallen): (Res<Others>, Query<(Entity, &Fallen)>),
    player: Query<Entity, With<Player>>,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        let Some((who, struck)) = harmed(message) else {
            continue;
        };
        let owner = match who {
            Harmed::Player => player.single().ok(),
            // Those the blow killed have fallen already.
            Harmed::Other(id) => (others.0.get(&id).copied())
                .or_else(|| (fallen.iter()).find_map(|(e, fallen)| (fallen.id == id).then_some(e))),
        };
        if let Some(owner) = owner
            && let Ok(mut owner) = commands.get_entity(owner)
        {
            owner.try_insert(TokenFlash::at(struck).critical(was_critical(message)));
        }
    }
}

#[cfg(test)]
mod tests;
