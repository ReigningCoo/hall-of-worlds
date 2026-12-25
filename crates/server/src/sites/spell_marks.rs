//! What spells leave on levels for a while (magic plan PR 11): water frozen
//! by ice (`Cell::Ice`, walked on, what was there put back after) and spell
//! fog, steam and Fog (`Level::set_spell_fog`, thinning sight; fog plan PRs 2
//! and 4), the thickest cloud still there counting. Kept by cell where plants
//! are (`PlantKey`, so the wilderness and its cutouts agree), until an action
//! tick, never saved: a restart thaws everything. Every tick each player's
//! level is given them as they are now, its cells sent again where that
//! changed, and those over are forgotten. Both are set on the mobs' copies of
//! the level too (`ServerWorld::on_levels`), whoever is there: fog hides from
//! them, and they walk on ice, making for the side if it thaws under them
//! (`entities::flounder`).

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
    /// Spell fog (steam, Fog): each cloud's density and the tick it clears
    /// at, so steam over Fog shows as steam only while it lasts.
    fog: BTreeMap<PlantKey, Vec<(FogDensity, u64)>>,
}

impl SpellMarks {
    /// Freezes the cell at `key`, which is `was`, until `until`; one frozen
    /// already keeps what it was, lasting the longer. Ice no spell made is
    /// left alone. Whether anything changed.
    pub(crate) fn freeze(&mut self, key: PlantKey, was: Cell, until: u64) -> bool {
        match self.ice.get_mut(&key) {
            Some((_, thaws)) => {
                let longer = until > *thaws;
                *thaws = until.max(*thaws);
                longer
            }
            None if was == Cell::Ice => false,
            None => {
                self.ice.insert(key, (was, until));
                true
            }
        }
    }

    /// Fog `density` thick over the cell at `key` until `until`; the same
    /// density there already lasts the longer, and while two clouds lie on a
    /// cell the thicker counts (`thickest`).
    pub(crate) fn fog(&mut self, key: PlantKey, density: FogDensity, until: u64) {
        let clouds = self.fog.entry(key).or_default();
        match clouds.iter_mut().find(|(d, _)| *d == density) {
            Some(kept) => kept.1 = kept.1.max(until),
            None => clouds.push((density, until)),
        }
    }
}

/// The thickest of `clouds` not yet cleared at `tick`, 0 for none.
fn thickest(clouds: &[(FogDensity, u64)], tick: u64) -> FogDensity {
    (clouds.iter())
        .filter(|(_, until)| *until > tick)
        .map(|(density, _)| *density)
        .max()
        .unwrap_or(0)
}

/// Sets the ice and spell fog on every copy of a level mobs go by, whether a
/// player is there or not.
fn mark_for_mobs(world: &mut ServerWorld, tick: u64) {
    let mut ices = Vec::new();
    for (&key, &(was, until)) in &world.spell_marks.ice {
        let wanted = if until > tick { Cell::Ice } else { was };
        let copies = world.on_levels(key).into_iter();
        ices.extend(copies.map(|(place, cell)| (place, cell, (was, wanted))));
    }
    for (place, cell, cells) in ices {
        world.populations.set_frozen(place, cell, cells, tick);
    }
    let mut fogs = Vec::new();
    for (&key, clouds) in &world.spell_marks.fog {
        let density = thickest(clouds, tick);
        let copies = world.on_levels(key).into_iter();
        fogs.extend(copies.map(|(place, cell)| (place, cell, density)));
    }
    for (place, cell, density) in fogs {
        world.populations.set_spell_fog(place, cell, density);
    }
}

/// Sets every player's level's ice and spell fog as they are now, and its
/// mobs' too, then forgets those over.
pub(crate) fn sync_spell_marks(clients: &mut [Client], world: &mut ServerWorld) {
    let marks = &world.spell_marks;
    if marks.ice.is_empty() && marks.fog.is_empty() {
        return;
    }
    let tick = world.action_clock.ticks();
    mark_for_mobs(world, tick);
    let marks = &world.spell_marks;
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
        for (&key, clouds) in &marks.fog {
            let Some((x, y)) = visit.cell_of(key) else {
                continue;
            };
            let wanted = thickest(clouds, tick);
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
    for clouds in marks.fog.values_mut() {
        clouds.retain(|(_, until)| *until > tick);
    }
    marks.fog.retain(|_, clouds| !clouds.is_empty());
}
