//! Dyestuffs (tailoring plan PR 1, owner 2026-12-01): what dyes cloth and
//! thread. Bought ones are items of their own (`ItemKind::Dyestuff`: kermes,
//! indigo, orchil, murex purple, oak galls, safflower, cochineal), counted and
//! stacking by dyestuff; plants that dye (woad, weld, madder, saffron crocus,
//! turmeric and henna herbs, walnut and elder fruit, onion) keep their own
//! items. Each has a colour and the mordant it wants (`Dyeing`), for PR 2,
//! which makes them into Dye in the Alchemy panel, Alum from Alum Stone
//! (`ItemKind::AlumStone`, counted, sold by herbalists) fixing them.
//! Research: `docs/context/research-tailoring.md`.

mod dev;
mod dyeing;
mod form;
mod kind;

pub use dev::dev_dyestuff;
pub use dyeing::{Dyeing, Mordant, PLANT_DYES, Plant, PlantDye};
pub use form::{DyestuffForm, new_item};
pub use kind::Dyestuff;

/// What one Alum Stone weighs, in grams: a lump of alunite to roast and leach.
pub const ALUM_STONE_GRAMS: u32 = 200;

#[cfg(test)]
mod tests;
