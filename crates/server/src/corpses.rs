//! Corpses (butchery, `shared::butchery`): a killed animal leaves one where it
//! fell (`leave`, from `entities::gear::bury`), kept in its level's save
//! (`LevelSave::corpses`) until emptied or `CORPSE_LASTS_SECONDS` have passed,
//! and everyone on the level is told of them (`sync`). Taking parts is
//! `connections::butcher`.

use std::collections::BTreeMap;

use shared::id::Id;

mod leave;
mod save;
mod tell;

pub(crate) use leave::leave;
pub(crate) use save::CorpseSave;
pub(crate) use tell::sync;

/// A level's corpses, by the dead animal's id.
pub(crate) type Corpses = BTreeMap<Id, CorpseSave>;

#[cfg(test)]
mod tests;
