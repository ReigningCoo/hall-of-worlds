//! Mobs' brains (mob combat abilities plan PR 9): at each think a mob is told
//! what it is like and what is about it as whole numbers (`Inputs`: race
//! traits, attributes, Health, Mana, ammo, potions, enemies and friends near,
//! a personality from its id and a hidden cunning, its hive), which a tiny
//! network of its category (`Net`, weights in `data/<category>.ron`) turns
//! into a score per intention, with a little noise. Server only. A category
//! with no trained net keeps the hand-written scores (`choice`). Hives share a
//! record thought once a tick for the whole hive (`hive`).

mod brains;
mod facts;
mod hive;
mod inputs;
mod judge;
mod net;
mod outputs;
mod personality;
#[cfg(feature = "debug-api")]
mod report;

pub(crate) use brains::{BrainFile, Brains};
pub(super) use facts::{Facts, Wellbeing, wellbeing_of};
#[cfg(test)]
pub(super) use hive::Caste;
pub(super) use hive::{HiveMember, Hives, think_hives};
pub(crate) use inputs::INPUTS;
#[cfg(any(test, feature = "debug-api"))]
pub(super) use inputs::NAMES;
pub(super) use judge::{Thought, describe, judge};
pub(crate) use net::{HIDDEN, Net};
pub(crate) use outputs::OUTPUTS;
pub(super) use outputs::{Judged, SLOTS};
#[cfg(any(test, feature = "debug-api"))]
pub(super) use personality::{Personality, cunning};
#[cfg(feature = "debug-api")]
pub(crate) use report::brain_report;

#[cfg(test)]
mod tests;
