//! What of a fight the player sees, for its sounds: shots and spells are
//! told to whoever sees some of their way, so where one left or landed may
//! still be out of sight. There the client plays nothing: the server sends
//! what is heard of it (`heard.rs`), by the same rule as here (its
//! `entities/heard.rs`).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::dungeon::{Level, line_is_clear};
use shared::facing::Cone;
use shared::spot::Spot;

use crate::common::{CurrentDungeon, PlayerCone, SpotPosition};
use crate::player::Player;

/// Whether `at` is in sight from `me` on `level`: the same cell, or a clear
/// line between the cells and inside the cone, if they see by one.
pub(super) fn sees(level: &Level, me: Spot, cone: Option<&Cone>, at: Spot) -> bool {
    let (from, to) = (me.cell(), at.cell());
    from == to || cone.is_none_or(|cone| cone.sees(at)) && line_is_clear(level, from, to)
}

/// What the player sees now.
#[derive(SystemParam)]
pub(super) struct InSight<'w, 's> {
    dungeon: Res<'w, CurrentDungeon>,
    cone: Res<'w, PlayerCone>,
    player: Query<'w, 's, &'static SpotPosition, With<Player>>,
}

impl InSight<'_, '_> {
    /// Whether the player sees `at`.
    pub fn has(&self, at: Spot) -> bool {
        (self.player.single())
            .is_ok_and(|me| sees(&self.dungeon.level, me.0, self.cone.0.as_ref(), at))
    }
}

#[cfg(test)]
mod tests;
