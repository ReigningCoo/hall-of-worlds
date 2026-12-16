//! Companions as mobs (companions plan PR 2): a pet, hireling or escortee a
//! character owns (`shared::companion`), standing on its owner's level and
//! taken along wherever they go by `crate::companions`. It fights on its
//! owner's side by its stance (`foes.rs`), keeps near them (`follow.rs`),
//! is a friend to them, their group and everyone's companions with them
//! (`feeling.rs`), and is knocked out at 0 Health, never killed
//! (`knocked.rs`). Never kept with a site.

mod feeling;
mod foes;
mod follow;
mod kept;
mod knocked;
mod made;

use shared::companion::Stance;
use shared::id::Id;

use super::Mob;

pub(in crate::entities) use feeling::companion_wants;
pub(in crate::entities) use follow::mind_follow;
pub(crate) use kept::Orders;
pub(crate) use made::{CompanionBody, companion_mob, spawn_as};

/// What ties a mob to its owner (`Mob::companion`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tie {
    /// The owner's entity id (their character's).
    pub(crate) owner: Id,
    /// Its name, as everyone is told it.
    pub(crate) name: String,
    pub(crate) stance: Stance,
    /// Everyone on its side: its owner, their group mates and every
    /// companion of theirs on the level, itself too. Kept up each tick.
    pub(crate) side: Vec<Id>,
    /// Who its owner last went for (Assist goes for them too).
    pub(crate) assist: Option<Id>,
    /// Where it was told to stay (Stay), the cell it keeps to.
    pub(crate) stay: Option<(i64, i64)>,
    /// Knocked out (`knocked.rs`): lying where it fell, until it gets up.
    pub(crate) out: bool,
    /// Got up while a fight was still on: fear from being hurt counts double
    /// until it has seen no enemy for a while. The tick an enemy was last
    /// seen.
    pub(crate) shaken: Option<u64>,
    /// Never afraid (a fearless race's pet): getting up doesn't shake it.
    pub(crate) fearless: bool,
}

impl Tie {
    /// A companion of `owner` called `name`, standing with them.
    pub(crate) fn new(owner: Id, name: String, stance: Stance) -> Self {
        Self {
            owner,
            name,
            stance,
            side: vec![owner],
            assist: None,
            stay: None,
            out: false,
            shaken: None,
            fearless: false,
        }
    }

    /// Whether `id` is on its side.
    pub(crate) fn sides_with(&self, id: Id) -> bool {
        self.owner == id || self.side.contains(&id)
    }
}

impl Mob {
    /// What ties it to its owner, if it is a companion.
    pub(crate) fn companion(&self) -> Option<&Tie> {
        self.companion.as_ref()
    }

    /// Whether it is a companion lying knocked out.
    pub(crate) fn knocked_out(&self) -> bool {
        self.companion.as_ref().is_some_and(|tie| tie.out)
    }

    /// Whether `id` is on its side, as a companion: its owner and theirs.
    pub(crate) fn sides_with(&self, id: Id) -> bool {
        self.companion
            .as_ref()
            .is_some_and(|tie| tie.sides_with(id))
    }
}

#[cfg(test)]
mod tests;
