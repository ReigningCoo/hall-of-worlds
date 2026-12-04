//! Dye (tailoring plan PR 2, owner 2026-12-01): the liquid dyestuffs are made
//! into in the Alchemy panel (`shared::alchemy`'s Grind), kept in bottles,
//! vessels and casks as `potion::Liquid::Dye`. Each holds a colour as whole
//! numbers (`Tint`) and whether it is fixed: made with Alum, or only from
//! dyestuffs wanting no mordant; an unfixed dye dyes a quality step poorer
//! (PR 3). Dyes poured together blend their colours by the millilitre, no
//! chemistry (`Tint::blend`, used by the Pour rule). Colours are named by the
//! nearest of a list of dyers' names (`colour_name`), as garments' blended
//! colours are (`armour::Dye::Blend`). See `docs/context/shared/dye.md`.

mod names;
mod roll;
mod tint;

pub use names::{COLOUR_NAMES, colour_name};
pub use roll::rolled_dye;
pub use tint::Tint;

#[cfg(test)]
mod tests;
