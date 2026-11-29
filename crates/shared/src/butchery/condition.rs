//! `Condition`: what about one dead animal decides the parts that only some
//! give (`livestock::Only`): young, old, an intact male.

use crate::gender::Gender;
use crate::id::Id;
use crate::livestock::{Carcass, LIFE_CYCLES, Only, Stage, age_hours};

/// The dead animal's state, worked out at its death.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Condition {
    pub young: bool,
    /// In the last quarter of its life cycle (`livestock::age_hours`).
    pub old: bool,
    /// A male not castrated (a Neutral animal is a castrate).
    pub intact_male: bool,
}

impl Condition {
    /// An animal's, from its id, gender and the world's clock (game minutes).
    /// A hunted animal, having no stages, is always grown and never old.
    pub fn of(animal: &Carcass, id: Id, gender: Gender, world_minutes: u64) -> Self {
        let intact_male = gender == Gender::Male;
        let Some(stages) = animal.stages else {
            return Self {
                intact_male,
                ..Self::default()
            };
        };
        let age = age_hours(id, world_minutes, stages);
        let old_from = stages.juvenile_until.max(1) * (LIFE_CYCLES - 1);
        Self {
            young: stages.at(age) == Stage::Young,
            old: age >= old_from,
            intact_male,
        }
    }

    /// Whether an animal like this gives a part asking `only`. Nothing is
    /// fattened or growing antlers yet.
    pub fn allows(self, only: Option<Only>) -> bool {
        match only {
            None => true,
            Some(Only::Young) => self.young,
            Some(Only::Old) => self.old,
            Some(Only::IntactMale) => self.intact_male,
            Some(Only::Fattened | Only::GrowingAntlers) => false,
        }
    }
}
