//! Bodies (butchery, `shared::butchery`; combat feedback plan PR 6): the dead
//! leave one where they fell (`leave`, from `entities::gear::bury`; a player's
//! on Hard and Ironman, `leave_player`) holding what they had, which lies on the
//! ground at its place as a bag hidden while the body lies there; an
//! animal's has parts to butcher. Kept in its level's save
//! (`LevelSave::corpses`) until `CorpseSave::gone`, and everyone on the level
//! is told of those they have seen (`sync`). Taking parts is
//! `connections::butcher`, taking its things the ground's own.

use std::collections::BTreeMap;

use shared::id::Id;

mod caught;
mod leave;
mod player;
mod save;
mod tell;

pub(crate) use caught::leave_caught;
pub(crate) use leave::leave;
use leave::{Shown, lie};
pub(crate) use player::leave_player;
pub(crate) use save::CorpseSave;
pub(crate) use tell::{ToldBody, sync};

/// A level's corpses, by the dead animal's id.
pub(crate) type Corpses = BTreeMap<Id, CorpseSave>;

#[cfg(test)]
mod tests;
