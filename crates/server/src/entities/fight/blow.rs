//! `MobBlow`: what a mob did in its fight this tick, landed once every
//! level has had its turn.

use shared::ability::Ability;
use shared::combat::{Body, Guard, Swing, Wielded};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::sheet::Attributes;

/// What a mob did to a player this tick, for the player's client to be told
/// once every level has had its turn; or to another mob (`mob_blows`).
pub(crate) enum MobBlow {
    Started {
        mob: Id,
        target: Id,
        /// Attack, or Ranged Attack for an archer's shot (`archer`).
        ability: Ability,
        lands_in: u32,
        ready_in: u32,
    },
    Landed {
        mob: Id,
        target: Id,
        kind: CreatureKind,
        attributes: Attributes,
        /// Boxed, as it is the most of this blow (`clippy::large_enum_variant`).
        wielded: Box<Wielded>,
        /// What spells on it do to its blow (a Curse).
        guard: Guard,
        /// A hireling's skill sheet (companions' home plan PR 4), boxed as
        /// most mobs have none.
        skills: Option<Box<shared::skill::Skills>>,
        swing: Swing,
        /// Where it stood as the blow landed.
        body: Body,
    },
    Fizzled {
        mob: Id,
        target: Id,
    },
    /// An archer's shot left (`archer`): it flies on its own from here.
    Loosed {
        mob: Id,
        target: Id,
    },
}

impl MobBlow {
    /// Who it is aimed at.
    pub(crate) fn target(&self) -> Id {
        match self {
            Self::Started { target, .. }
            | Self::Landed { target, .. }
            | Self::Fizzled { target, .. }
            | Self::Loosed { target, .. } => *target,
        }
    }
}
