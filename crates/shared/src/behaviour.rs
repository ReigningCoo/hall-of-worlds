//! How each race of creature behaves (mob behaviour plan PR 1): its drives,
//! who it defends, its alarm call, what it hunts, how it flees, whether fences
//! stop it, whether it fears open fire and what it wants, as data
//! (`behaviour/behaviours.ron`, built in, plus a server's mods by race); its
//! temper towards strangers; and bands, the groups mobs belong to, each rolling
//! a variant of its race with its own allies, rivals and enemies; and hives,
//! families of castes round a queen, by breed (`Breed`, `Caste`).
//! Only the server uses the data beyond `Temper`, and it is never sent to
//! clients. See `docs/context/shared/behaviour.md` and `docs/context/mob-behaviour.md`.

mod active;
mod band;
mod breed;
mod caste;
mod def;
mod desire;
mod member;
mod placed;
mod relation;
mod table;
mod temper;

pub use active::{Active, ROUSED_WITHIN};
pub use band::{Band, BandVariant, Family, Member};
pub use breed::{Breed, Castes, Defence, HiveWeights};
pub use caste::Caste;
pub use def::{Alarm, BehaviourDef, Defends, Desire, Drives, Fences, Flee};
pub use relation::Relation;
pub use table::Behaviours;
pub use temper::Temper;

#[cfg(test)]
mod hive_tests;
#[cfg(test)]
mod placed_tests;
#[cfg(test)]
mod tests;
