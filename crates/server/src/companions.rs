//! Companions on the server (companions plan PR 2): each character's pets,
//! hirelings and escortees (`shared::companion`), saved with the character
//! (`storage::CompanionSave`) and made as mobs (`entities::companion`) on
//! whatever level their owner is on. Every tick (`keep`) they are brought
//! along when their owner changes level, held while their owner is on the
//! world map or in the Hall (not seen there yet), told their owner's side and
//! stance, and taken away once their owner has left the world. The client's
//! asks (`ask`) change their stance, name, script and toggles or let them go;
//! it is told of them all on joining and when one changes (`tell`).

mod ask;
#[cfg(any(test, feature = "debug-api"))]
mod give;
mod keep;
mod look;
mod tell;

#[cfg(feature = "debug-api")]
pub(crate) mod debug_api;

use shared::id::Id;

use crate::entities::Mob;
use crate::storage::CompanionSave;

pub(crate) use ask::ask;
#[cfg(any(test, feature = "debug-api"))]
pub(crate) use give::{Rolled, give};
pub(crate) use keep::keep;

/// A client's companions: each as saved, and the mob itself while its
/// owner is off any level (`Kept::held`).
#[derive(Default)]
pub(crate) struct Companions {
    pub(crate) kept: Vec<Kept>,
    /// Whether the client has been told of them all since joining.
    told: bool,
}

/// One companion of a client's.
pub(crate) struct Kept {
    pub(crate) save: CompanionSave,
    /// The mob while its owner is on the world map or in the Hall: put on
    /// the next level they go to as it was (its Health too).
    held: Option<Mob>,
}

impl Companions {
    /// A character's companions as saved.
    pub(crate) fn loaded(saved: Vec<CompanionSave>) -> Self {
        Self {
            kept: (saved.into_iter())
                .map(|save| Kept { save, held: None })
                .collect(),
            told: false,
        }
    }

    /// What is saved of them.
    pub(crate) fn to_save(&self) -> Vec<CompanionSave> {
        self.kept.iter().map(|kept| kept.save.clone()).collect()
    }

    /// Their ids.
    pub(crate) fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.kept.iter().map(|kept| kept.save.companion.id)
    }
}

#[cfg(test)]
mod tests;
