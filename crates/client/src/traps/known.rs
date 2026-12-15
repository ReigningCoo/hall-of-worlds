//! The traps the player knows on their level, as the server tells them
//! (`ServerMessage::Traps`, whenever that changes), forgotten on going to
//! another map until told again.

use bevy::prelude::*;
use shared::protocol::ServerMessage;
use shared::trap::{KnownSafety, KnownTrap};

use crate::connection::FromServer;

/// Every trap the player knows on their level: found (kind unknown) or
/// identified, with any safety found. For `dungeon_map` to draw and name,
/// and for Disarm Trap and Set Trap to aim at.
#[derive(Resource, Default, Debug, Clone, PartialEq, Eq)]
pub struct KnownTraps(pub Vec<KnownTrap>);

impl KnownTraps {
    /// The known trap set in cell `(x, y)` (a door's or chest's too), if any.
    pub fn at(&self, x: i64, y: i64) -> Option<&KnownTrap> {
        let cell = (i32::try_from(x).ok()?, i32::try_from(y).ok()?);
        self.0.iter().find(|trap| trap.at.cell() == cell)
    }

    /// The safety found in cell `(x, y)`, with its trap, if any.
    pub fn safety_at(&self, x: i64, y: i64) -> Option<(&KnownTrap, KnownSafety)> {
        let cell = (i32::try_from(x).ok()?, i32::try_from(y).ok()?);
        (self.0.iter()).find_map(|trap| trap.safety.filter(|s| s.at == cell).map(|s| (trap, s)))
    }
}

/// Keeps `KnownTraps` as told.
pub(super) fn take_traps(
    mut from_server: MessageReader<FromServer>,
    mut known: ResMut<KnownTraps>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Traps(traps, _) => known.set_if_neq(KnownTraps(traps.clone())),
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. } => known.set_if_neq(KnownTraps::default()),
            _ => false,
        };
    }
}
