//! The World Gate standing dark in the wilderness round the player, for
//! relighting it.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::dark_gate::{GateState, RELIGHT_REACH};
use shared::protocol::LevelKind;
use shared::wilderness::SCALE;

use super::BrokenGates;
use crate::common::{CurrentDungeon, CurrentWorld};

/// Where the dark gate near the player is, if the server told of one.
#[derive(SystemParam)]
pub struct DarkGateHere<'w> {
    world: Option<Res<'w, CurrentWorld>>,
    broken: Res<'w, BrokenGates>,
    dungeon: Res<'w, CurrentDungeon>,
}

impl DarkGateHere<'_> {
    /// Its cell, on the copy of the planet nearest `x`.
    pub fn cell(&self, x: i64) -> Option<(i64, i64)> {
        let wild = self.dungeon.info.as_ref()?.kind == LevelKind::Wilderness;
        let world = self.world.as_ref().filter(|_| wild)?;
        let is_dark = |place: u32| {
            let told = self.broken.0.get(&place);
            told.is_some_and(|gate| gate.state == GateState::Dark)
        };
        let gate = world.gates.iter().find(|gate| is_dark(gate.place))?;
        let at = (gate.x * SCALE + SCALE / 2, gate.y * SCALE + SCALE / 2);
        Some((nearest_copy(at.0, x, world.surface.width() * SCALE), at.1))
    }

    /// Whether it is near enough to `at` to be relit from there.
    pub fn in_reach(&self, at: (i64, i64)) -> bool {
        self.cell(at.0)
            .is_some_and(|(x, y)| (x - at.0).abs().max((y - at.1).abs()) <= RELIGHT_REACH)
    }
}

/// `x` moved whole turns round a planet `width` cells about to be nearest
/// `from`.
fn nearest_copy(x: i64, from: i64, width: i64) -> i64 {
    x + (from - x + width / 2).div_euclid(width) * width
}

#[cfg(test)]
mod tests;
