//! `Category`: which brain a mob thinks with, and how often at rest.

use shared::behaviour::{BehaviourDef, Temper};
use shared::grimoire::{Grimoire, MobMagic};

use super::super::Mob;

/// A kind of thinker: one brain each (`brain`), the race's traits its inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Category {
    /// Grazers and anything that keeps away: thinks least at rest.
    Prey,
    /// Hunters and animals that stand their ground.
    Predator,
    /// The peoples (those with an alignment): goblins, orcs and the like.
    Warband,
    /// One that knows spells (`MobMagic`): thinks every `IN_FIGHT` in a fight.
    Caster,
    /// A member of a hive (`brain::HiveMember`): giant ants.
    Hive,
}

impl Category {
    /// What `mob` is, by its race's behaviour `def` and its magic.
    pub(in crate::entities) fn of(mob: &Mob, def: &BehaviourDef, grimoire: &Grimoire) -> Self {
        if mob.hive.is_some() {
            return Self::Hive;
        }
        if MobMagic::of_member(mob.member(), mob.id, grimoire).is_some() {
            return Self::Caster;
        }
        if mob.alignment.is_some() {
            return Self::Warband;
        }
        let stands = matches!(mob.temper(), Temper::Hostile | Temper::Territorial);
        match stands || !def.hunts.is_empty() {
            true => Self::Predator,
            false => Self::Prey,
        }
    }

    /// What it is called in Inspect.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Prey => "prey",
            Self::Predator => "predator",
            Self::Warband => "warband",
            Self::Caster => "caster",
            Self::Hive => "hive",
        }
    }
}
