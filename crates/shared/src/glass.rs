//! Glass's goods (glass and pottery plan PR 1, owner 2026-12-01): what a
//! glassworks sells and Glassblowing will melt and blow (its rules come in
//! PR 2). Glass itself is stock (`shared::stock`'s `Stock::Glass`), a piece
//! keeping its grams, its colour by key in `StockForm::source`
//! (`GlassColour`); broken or bought glass is cullet, remelted the same.
//! The raw batch is counted items without quality: Sand, Soda and Lime, and
//! the colourants (`ItemKind::Colourant`, which by its form: `Colourant`).
//! Wood ash for forest glass is the existing Ash, lead for crystal a Lead
//! ingot, gold for ruby a Gold ingot. Research: `glass-pottery-research.md`
//! in the Crafting chats' notes.

mod colour;
mod colourant;

pub use colour::GlassColour;
pub use colourant::{Colourant, ColourantForm, dev_colourant, new_colourant};

/// What one Sand weighs, in grams: a sack of clean quartz sand.
pub const SAND_GRAMS: u32 = 1000;
/// What one Soda weighs, in grams: a lump of natron or soda ash.
pub const SODA_GRAMS: u32 = 500;
/// What one Lime weighs, in grams: burnt lime or crushed shell, the
/// stabiliser.
pub const LIME_GRAMS: u32 = 250;

#[cfg(test)]
mod tests;
