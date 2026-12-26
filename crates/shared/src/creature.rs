//! Kinds of creature: the same for players and, later, mobs. What each kind's
//! body is like, and so what it can wear. See `docs/context/shared/creature.md`.
//!
//! A table here, as with kinds of item. Different bodies use different locations
//! (`Forelegs` isn't `Legs`), so trousers don't fit a horse, and a centaur is a
//! human top on those.

// Split into files (`cargo xtask lint` keeps files small).
mod animals;
mod ants;
mod arachnids;
mod blobs;
mod bodies;
mod constrict;
mod def;
mod dragons;
mod fishes;
mod floaters;
mod guesses;
mod kind;
mod layer;
mod livestock;
mod livestock_birds;
mod livestock_more;
mod names;
mod natural;
mod peoples;
mod plains;
mod predators;
mod reptiles;
mod senses;
mod serpents;
mod size;
mod taurs;
mod venom;
mod vermin;
mod wild_birds;
mod woodland;

pub use crate::behaviour::Temper;
pub use constrict::{COILS_MS, coiled, coils_ms};
pub use def::{BodyPart, CreatureDef};
pub use kind::CreatureKind;
pub use layer::{Layer, Location};
pub(crate) use names::three_alike;
pub use natural::{Coat, NaturalArmour, Over};
pub use senses::{Acuity, DarkSight, Senses};
pub use size::Size;

impl CreatureKind {
    /// Every kind, alphabetically.
    pub const ALL: [Self; 83] = [
        Self::Alpaca,
        Self::Antelope,
        Self::BactrianCamel,
        Self::Bat,
        Self::Bear,
        Self::Beggar,
        Self::Birdfolk,
        Self::Bison,
        Self::Boar,
        Self::Cattle,
        Self::Centaur,
        Self::Chicken,
        Self::Coo,
        Self::Crocodile,
        Self::Crow,
        Self::Deer,
        Self::Donkey,
        Self::Dragon,
        Self::Drake,
        Self::Drider,
        Self::Dromedary,
        Self::Duck,
        Self::Dwarf,
        Self::Eagle,
        Self::Eel,
        Self::Elf,
        Self::Elk,
        Self::Fish,
        Self::FloatingEye,
        Self::Fox,
        Self::Giant,
        Self::GiantAnt,
        Self::GiantBeetle,
        Self::GiantCentipede,
        Self::GiantLizard,
        Self::GiantScorpion,
        Self::GiantSpider,
        Self::Goat,
        Self::Goblin,
        Self::Goose,
        Self::Guineafowl,
        Self::Halfling,
        Self::Hare,
        Self::Hawk,
        Self::Horse,
        Self::Human,
        Self::Hyena,
        Self::Jackal,
        Self::Kobold,
        Self::Leopard,
        Self::Lion,
        Self::Lizardfolk,
        Self::Llama,
        Self::Lynx,
        Self::Minotaur,
        Self::Mule,
        Self::MuscovyDuck,
        Self::MuteSwan,
        Self::Ooze,
        Self::Orc,
        Self::Owl,
        Self::Pig,
        Self::Pigeon,
        Self::Python,
        Self::Quail,
        Self::Rabbit,
        Self::Raven,
        Self::Reindeer,
        Self::ScorpionMan,
        Self::Shark,
        Self::Sheep,
        Self::Slime,
        Self::Tiger,
        Self::Tortoise,
        Self::Turkey,
        Self::Viper,
        Self::Vulture,
        Self::WaterBuffalo,
        Self::WildDog,
        Self::Wolf,
        Self::Wyrm,
        Self::Wyvern,
        Self::Yak,
    ];
}

#[cfg(test)]
mod tests;
