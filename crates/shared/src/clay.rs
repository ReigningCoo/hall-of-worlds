//! Pottery's goods (glass and pottery plan PR 1, owner 2026-12-01): what a
//! potter sells and Pottery will wedge, throw, glaze and fire (its rules
//! come in PR 3). Clay itself is stock (`shared::stock`'s `Stock::Clay`), a
//! lump keeping its grams, its body the material it fires into
//! (Earthenware, Stoneware or Porcelain: `BODIES`). Temper is Sand
//! (`shared::glass`) or Grog, crushed fired pottery, counted without
//! quality; glazes are counted pots (`ItemKind::Glaze`, which by its form:
//! `Glaze`). Ash and salt glazes use the existing Ash and Salt items.
//! Research: `glass-pottery-research.md` in the Crafting chats' notes.

mod glaze;

pub use glaze::{Glaze, GlazeForm, dev_glaze, new_glaze};

use crate::material::Material;

/// The bodies clay fires into, plainest first.
pub const BODIES: [Material; 3] = [
    Material::Earthenware,
    Material::Stoneware,
    Material::Porcelain,
];

/// What one Grog weighs, in grams: a bag of crushed fired pottery.
pub const GROG_GRAMS: u32 = 500;

#[cfg(test)]
mod tests;
