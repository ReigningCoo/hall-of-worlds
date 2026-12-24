//! Livestock: the 26 animals people keep (owner's research, 2026-11-19), as a
//! table of data with lookups and no gameplay yet. Each row (`LivestockDef`)
//! says where it is kept, its wild form and feral herds, what it eats and how
//! it feels about water, what it gives while alive at game rates (`Produce`),
//! its life stages (`Stages`), its meat by quality (`Meat`, cut names chosen
//! by hash, carcass shares), its hide (`Hide`) and whether it is a pet. Organs,
//! fats and other parts (`Parts`) come from their own table, naming the
//! animals they come from. Animals hunted but never kept (wolves) have their
//! own small table (`Hunted`), and both are seen alike as a `Carcass` by
//! butchering (`shared::butchery`). The plan: livestock PRs 1 to 8 (this is PR 1);
//! research and the owner's decisions: `docs/context/research-livestock.md`.

mod age;
mod carcass;
mod def;
mod drop;
mod hide;
mod hunted;
mod meat;
mod parts;
mod parts_table;
mod produce;
mod stages;
mod stages_of;
mod table;
mod traits;
mod wild_place;

pub use age::{LIFE_CYCLES, age_hours, stage_of};
pub use carcass::Carcass;
pub use def::{LivestockDef, Pet, Wild};
pub use drop::{OUT_OF, organ_requirement, stone_chance};
pub use hide::{Cure, HIDE_ROTS_AFTER_SECONDS, Hide, YoungHide};
pub use hunted::Hunted;
pub use meat::{ByQuality, Meat, SHARES, YOUNG_YIELD_PERCENT};
pub use parts::{Animals, Fat, Only, Organ, Part};
pub use parts_table::Parts;
pub use produce::{Per, Produce, Product};
pub use stages::{Adult, GAME_HOURS_A_MONTH, Sexed, Stage, Stages};
pub use stages_of::stages_of;
pub use table::Livestock;
pub use traits::{Class, Diet, Often, Rarity, Water};
pub use wild_place::{COLD_UP_TO, HOT_FROM, Place, Warmth};

#[cfg(test)]
mod tests;
