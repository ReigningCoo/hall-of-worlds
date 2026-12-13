//! Breeds (mob combat abilities plan PR 12): a race that lives in hives lists
//! its breeds in `behaviours.ron`, so a server's mods can add more. Each hive
//! rolls one by weight from its family's number. A breed says how its hive
//! looks and fights (its colour, a sting), how many members it has and of
//! which castes, and how its colony weighs things: an expansion drive split
//! into scouting, foraging and protecting, when it turns on intruders, and how
//! strongly an alarm recruits. The weights shape behaviour only (plan PR 13):
//! hives never grow or found new nests.

use serde::{Deserialize, Serialize};

use super::Family;
use crate::rng::Seed;

/// When a colony turns on someone who isn't one of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Defence {
    /// Only near the queen: it mostly lets intruders elsewhere be.
    Queen,
    /// Anywhere near the nest (the queen's chamber and round it).
    Nest,
    /// Near any member, even a lone worker far from home.
    Member,
}

/// How many of each caste in 100 a hive's members are, besides its queen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Castes {
    pub workers: u8,
    pub scouts: u8,
    pub soldiers: u8,
}

/// How a colony weighs things, 0 to 100 each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiveWeights {
    /// The expansion drive's part for ranging out to find new ground.
    pub scouting: u8,
    /// Its part for fetching food back.
    pub foraging: u8,
    /// Its part for keeping the nest and its members safe.
    pub protecting: u8,
    /// How many members an alarm brings, and from how far.
    pub recruitment: u8,
}

impl HiveWeights {
    /// Each weight with its name, for checking and showing.
    pub fn named(self) -> [(&'static str, u8); 4] {
        [
            ("scouting", self.scouting),
            ("foraging", self.foraging),
            ("protecting", self.protecting),
            ("recruitment", self.recruitment),
        ]
    }
}

/// One breed of a race that lives in hives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breed {
    /// Its id for good: lower case, digits and `_`.
    pub key: String,
    /// How often a hive is this breed among its race's breeds.
    pub weight: u32,
    /// Its coat, by the name of one of its race's Coat choices ("Red").
    pub colour: String,
    /// Whether its members sting as well as bite.
    #[serde(default)]
    pub sting: bool,
    /// How many members a hive has besides its queen, least and most.
    pub members: (u8, u8),
    pub castes: Castes,
    pub weights: HiveWeights,
    pub defence: Defence,
}

impl Breed {
    /// The breed a hive rolls among these (none: `None`).
    pub fn rolled(breeds: &[Breed], family: Family) -> Option<(usize, &Breed)> {
        let total: u64 = breeds.iter().map(|b| u64::from(b.weight)).sum();
        let mut left = Seed::new(family.0).derive("breed").value() % total.max(1);
        breeds.iter().enumerate().find(|(_, breed)| {
            let here = left < u64::from(breed.weight);
            left = left.saturating_sub(u64::from(breed.weight));
            here
        })
    }
}

impl Breed {
    /// What is wrong with it, for a mod's author: its key, weight, colour,
    /// members, castes and weights.
    pub(super) fn check(&self, race: crate::creature::CreatureKind) -> Result<(), String> {
        let key = &self.key;
        if !super::def::is_key(key) {
            return Err(format!("{race:?}: the breed {key:?} isn't a key"));
        }
        if self.weight == 0 {
            return Err(format!("{race:?}: the breed {key:?} has no weight"));
        }
        if !race.def().looks.contains(&crate::sheet::Trait::Caste) {
            return Err(format!(
                "{race:?} has breeds but no castes to live in hives"
            ));
        }
        let coats = crate::sheet::Trait::CoatColour.choices_for(race);
        if !coats.iter().any(|choice| choice.name == self.colour) {
            return Err(format!(
                "{race:?}: the breed {key:?}'s colour {:?} isn't one of its coats",
                self.colour
            ));
        }
        let (least, most) = self.members;
        if least == 0 || least > most {
            return Err(format!(
                "{race:?}: the breed {key:?} has {least} to {most} members"
            ));
        }
        let Castes {
            workers,
            scouts,
            soldiers,
        } = self.castes;
        if u16::from(workers) + u16::from(scouts) + u16::from(soldiers) == 0 {
            return Err(format!("{race:?}: the breed {key:?} has no castes"));
        }
        for (name, value) in self.weights.named() {
            if value > 100 {
                return Err(format!(
                    "{race:?}: {key:?}'s {name} is {value}, more than 100"
                ));
            }
        }
        Ok(())
    }
}
