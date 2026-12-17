//! Taming a wild animal (companions plan PR 8): who may be tamed, what each
//! eats, and the check of Social › Animals › Taming against the animal's
//! Will and temper. A tamed animal becomes its tamer's pet, within their
//! limits and room (`may_own`); a failure may leave it unmoved, scare it off
//! or anger it. The server runs it (`Ability::Tame` on a creature); the
//! client greys the ability by the same rules.

mod food;
mod who;

pub use food::{Eats, eats, food_for};
pub use who::{Untameable, is_predator, tameable};

use serde::{Deserialize, Serialize};

use crate::behaviour::Temper;
use crate::livestock::Stage;

/// Taming's path in the skill tree: the check counts it and the nodes above
/// it (`Skills::total`), Animals and Social.
pub const TAMING: &str = "social/animals/taming";

/// How long offering the food takes, in seconds.
pub const TAME_SECONDS: u64 = 3;

/// The least and most chance of taming, in percent: never sure either way.
pub const LEAST_CHANCE: u32 = 5;
pub const MOST_CHANCE: u32 = 95;

/// What a taming is checked by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TameCheck {
    /// The tamer's Taming check, as a whole percentage (`Skills::total`).
    pub taming: u32,
    /// The tamer's Empathy.
    pub empathy: u16,
    /// The animal's Will.
    pub will: u16,
    /// Its temper (never Hostile: those can't be tamed).
    pub temper: Temper,
    /// How grown it is: the young are easier.
    pub stage: Stage,
    /// A hunter of other animals: harder.
    pub predator: bool,
}

impl TameCheck {
    /// The chance of taming it, in percent (Claude's first guesses): 40, plus
    /// the Taming check, plus a quarter of the tamer's Empathy over 100, less
    /// half the animal's Will over 100; Friendly +20, Timid −10, Territorial
    /// −20; a predator −25; young +30, juvenile +15. Kept within 5 and 95.
    pub fn chance(&self) -> u32 {
        let temper = match self.temper {
            Temper::Friendly => 20,
            Temper::Neutral => 0,
            Temper::Timid => -10,
            Temper::Territorial => -20,
            Temper::Hostile => -100,
        };
        let stage = match self.stage {
            Stage::Young => 30,
            Stage::Juvenile => 15,
            Stage::Adult => 0,
        };
        let chance = 40 + i64::from(self.taming) + (i64::from(self.empathy) - 100) / 4
            - (i64::from(self.will) - 100) / 2
            + temper
            + stage
            - if self.predator { 25 } else { 0 };
        chance.clamp(i64::from(LEAST_CHANCE), i64::from(MOST_CHANCE)) as u32
    }

    /// What came of it, by two rolls from the same hash (`roll`, any
    /// number): tamed below the chance; else a predator or a territorial one
    /// is angered half the time and scared off the rest, a timid one always
    /// scared, and anything else scared half the time and unmoved the rest.
    pub fn outcome(&self, roll: u64) -> Taming {
        if roll % 100 < u64::from(self.chance()) {
            return Taming::Tamed;
        }
        let half = (roll / 100).is_multiple_of(2);
        match (
            self.predator || self.temper == Temper::Territorial,
            self.temper,
        ) {
            (true, _) if half => Taming::Angered,
            (true, _) | (false, Temper::Timid) => Taming::Scared,
            _ if half => Taming::Scared,
            _ => Taming::Unmoved,
        }
    }
}

/// What came of offering food to tame an animal (`Landed::Tamed`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Taming {
    /// It is the tamer's pet now.
    Tamed,
    /// It ate, and stays wild.
    Unmoved,
    /// It took fright and runs.
    Scared,
    /// It turned on the tamer.
    Angered,
    /// It was too wary: neither unaware of anyone nor calm.
    NotCalm,
    /// It can't be tamed at all (`Untameable`).
    Untameable(Untameable),
    /// Nothing it eats is carried.
    NoFood,
}

impl Taming {
    /// Every kind (tests).
    pub const SAMPLES: [Self; 9] = [
        Self::Tamed,
        Self::Unmoved,
        Self::Scared,
        Self::Angered,
        Self::NotCalm,
        Self::Untameable(Untameable::NotAnAnimal),
        Self::Untameable(Untameable::TooWild),
        Self::Untameable(Untameable::Owned),
        Self::NoFood,
    ];

    /// Its message in `companion.ftl`.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Tamed => "companion-tame-tamed",
            Self::Unmoved => "companion-tame-unmoved",
            Self::Scared => "companion-tame-scared",
            Self::Angered => "companion-tame-angered",
            Self::NotCalm => "companion-tame-not-calm",
            Self::Untameable(why) => why.key(),
            Self::NoFood => "companion-tame-no-food",
        }
    }
}

#[cfg(test)]
mod tests;
