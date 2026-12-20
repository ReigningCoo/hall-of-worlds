//! The clouds spells leave (`SpellNews::Clouds`: steam, the Fog spell), kept
//! a cell at a time until each clears, for drawing. Where two meet the
//! thicker counts while it lasts, as on the server.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::fog::FogDensity;
use shared::protocol::{ServerMessage, SpellNews};

use crate::connection::FromServer;

/// Each cell's clouds: how thick and when each clears, in seconds of Bevy's
/// clock.
#[derive(Resource, Default)]
pub(super) struct SpellFog {
    cells: HashMap<(i64, i64), Vec<(FogDensity, f64)>>,
    /// Set on going to another map, so the drawn fog starts afresh.
    pub(super) moved: bool,
}

impl SpellFog {
    /// A cloud `density` thick over `cell` until `ends`.
    pub(super) fn lay(&mut self, cell: (i64, i64), density: FogDensity, ends: f64) {
        self.cells.entry(cell).or_default().push((density, ends));
    }

    /// The thickest cloud over `cell` at `now`, 0 if none.
    pub(super) fn at(&self, cell: (i64, i64), now: f64) -> FogDensity {
        self.cells.get(&cell).map_or(0, |clouds| {
            clouds
                .iter()
                .filter(|(_, ends)| *ends > now)
                .map(|(density, _)| *density)
                .max()
                .unwrap_or(0)
        })
    }

    /// Whether any cloud is left at all.
    pub(super) fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Forgets clouds cleared by `now`.
    pub(super) fn forget_cleared(&mut self, now: f64) {
        self.cells.retain(|_, clouds| {
            clouds.retain(|(_, ends)| *ends > now);
            !clouds.is_empty()
        });
    }

    fn clear(&mut self) {
        self.cells.clear();
        self.moved = true;
    }
}

/// Keeps the clouds as the server tells, forgetting them on going to
/// another map.
pub(super) fn take_spell_fog(
    mut from_server: MessageReader<FromServer>,
    mut fog: ResMut<SpellFog>,
    time: Res<Time>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Spell(SpellNews::Clouds {
                cells,
                millis,
                density,
            }) => {
                let ends = now + f64::from(*millis) / 1000.0;
                for &cell in cells {
                    fog.lay(cell, *density, ends);
                }
            }
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. }
            | ServerMessage::Teleported { .. } => fog.clear(),
            _ => {}
        }
    }
    if !fog.is_empty() {
        fog.forget_cleared(now);
    }
}
