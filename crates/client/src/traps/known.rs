//! The traps the player knows on their level, as the server tells them
//! (`ServerMessage::Traps`, whenever that changes), with the puzzle parts
//! they know there (trap puzzles plan PR 4), forgotten on going to another
//! map until told again.

use bevy::prelude::*;
use shared::protocol::ServerMessage;
use shared::trap::{KnownPart, KnownSafety, KnownTrap};

use crate::connection::FromServer;

/// Every trap the player knows on their level: found (kind unknown) or
/// identified, with any safety found; and every puzzle part they see or
/// remember there, with the trap it works once Detect Traps has told. For
/// `dungeon_map` to draw and name, and for Disarm Trap and Set Trap to aim
/// at.
#[derive(Resource, Default, Debug, Clone, PartialEq, Eq)]
pub struct KnownTraps(pub Vec<KnownTrap>, pub Vec<KnownPart>);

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

    /// The puzzle part worked at `(x, y)`: a lever's or wheel's wall cell,
    /// a floor stone's own cell.
    pub fn part_at(&self, x: i64, y: i64) -> Option<&KnownPart> {
        let cell = (i32::try_from(x).ok()?, i32::try_from(y).ok()?);
        (self.1.iter()).find(|part| part.wall.unwrap_or(part.cell) == cell)
    }

    /// The known trap with id `id` on this level, if any.
    pub fn by_id(&self, id: shared::id::Id) -> Option<&KnownTrap> {
        self.0.iter().find(|trap| trap.id == id)
    }
}

/// Keeps `KnownTraps` as told.
pub(super) fn take_traps(
    mut from_server: MessageReader<FromServer>,
    mut known: ResMut<KnownTraps>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Traps(traps, parts) => {
                known.set_if_neq(KnownTraps(traps.clone(), parts.clone()))
            }
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. } => known.set_if_neq(KnownTraps::default()),
            _ => false,
        };
    }
}
