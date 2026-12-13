//! Colonies (mob combat abilities plan PR 13, the hand-written baseline the
//! trained hive brain has to beat): a hive decides for itself almost as one
//! individual, picking a goal once a tick (`Goal`: guard, forage, expand
//! towards somewhere, defend against someone, answer an alarm, or broken once
//! its queen is dead) by its breed's weights and defence
//! (`shared::behaviour::Breed`). Each member is told its colony's `Orders`
//! and follows them by its caste in the other brains' ways: workers forage
//! and keep away like prey, scouts range out and lay the trail, soldiers
//! guard and answer alarms like predators, the queen stays in her chamber.
//! A trained colony net (`net`, plan PR 14) may weigh its goal instead
//! (`judge`), never widening whom its breed turns on.

mod count;
mod decide;
mod errand;
mod goal;
mod inputs;
mod intruder;
mod judge;
mod net;
mod pick;
mod wants;

pub(in crate::entities) use decide::{decide, describe};
pub(crate) use goal::{Goal, Orders};
pub(crate) use net::{COLONY_HIDDEN, COLONY_INPUTS, COLONY_OUTPUTS, fits as colony_net_fits};
pub(in crate::entities) use wants::{colony_wants, expendable, flees_harm};

#[cfg(test)]
mod judge_tests;
#[cfg(test)]
mod tests;
