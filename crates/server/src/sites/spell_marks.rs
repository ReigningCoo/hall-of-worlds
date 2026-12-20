//! What spells leave on levels for a while (magic plan PR 11): water frozen
//! by ice (`Cell::Ice`, walked on, what was there put back after) and spell
//! fog such as steam (`Level::set_spell_fog`, thinning sight; fog plan PR 2). Kept by cell where plants
//! are (`PlantKey`, so the wilderness and its cutouts agree), until an action
//! tick, never saved: a restart thaws everything. Every tick each player's
//! level is given them as they are now, its cells sent again where that
//! changed, and those over are forgotten.

use std::collections::BTreeMap;

use shared::dungeon::Cell;
use shared::fog::FogDensity;

use super::doors::changed_at;
use super::plants::PlantKey;
use super::update_sight;
use crate::ServerWorld;
use crate::connections::Client;

/// Ice and steam on levels, and until when.
#[derive(Default)]
pub(crate) struct SpellMarks {
    /// Frozen water: what the cell was, and the tick it thaws at.
    ice: BTreeMap<PlantKey, (Cell, u64)>,
    /// Spell fog (steam): how thick, and the tick it clears at.
    fog: BTreeMap<PlantKey, (FogDensity, u64)>,
}

impl SpellMarks {
    /// Freezes the cell at `key`, which is `was`, until `until`; one frozen
    /// already keeps what it was, lasting the longer.
    pub(crate) fn freeze(&mut self, key: PlantKey, was: Cell, until: u64) {
        let kept = self.ice.entry(key).or_insert((was, until));
        kept.1 = kept.1.max(until);
    }

    /// Fog `density` thick over the cell at `key` until `until`; where there
    /// is some already, the thicker and the longer are kept.
    pub(crate) fn fog(&mut self, key: PlantKey, density: FogDensity, until: u64) {
        let kept = self.fog.entry(key).or_insert((density, until));
        *kept = (kept.0.max(density), kept.1.max(until));
    }
}

/// Sets every player's level's ice and spell fog as they are now, then forgets
/// those over.
pub(crate) fn sync_spell_marks(clients: &mut [Client], world: &mut ServerWorld) {
    let marks = &world.spell_marks;
    if marks.ice.is_empty() && marks.fog.is_empty() {
        return;
    }
    let tick = world.action_clock.ticks();
    for client in clients.iter_mut() {
        let Some(visit) = &mut client.visit else {
            continue;
        };
        let mut changed = false;
        for (&key, &(was, until)) in &marks.ice {
            let Some((x, y)) = visit.cell_of(key) else {
                continue;
            };
            let now = visit.cells().cell(x, y);
            let wanted = if until > tick { Cell::Ice } else { was };
            if now != wanted && (now == was || now == Cell::Ice) {
                visit.level.level.set(x, y, wanted);
                changed_at(visit, x, y);
                changed = true;
            }
        }
        for (&key, &(density, until)) in &marks.fog {
            let Some((x, y)) = visit.cell_of(key) else {
                continue;
            };
            let wanted = if until > tick { density } else { 0 };
            if visit.cells().spell_fog_at(x, y) != wanted {
                visit.level.level.set_spell_fog(x, y, wanted);
                changed_at(visit, x, y);
                changed = true;
            }
        }
        if changed {
            // Gone: noticed when its messages are next read.
            let _ = update_sight(client);
        }
    }
    let marks = &mut world.spell_marks;
    marks.ice.retain(|_, (_, until)| *until > tick);
    marks.fog.retain(|_, (_, until)| *until > tick);
}
