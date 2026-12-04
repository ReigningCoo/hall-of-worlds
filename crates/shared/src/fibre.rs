//! Raw fibre (tailoring plan PR 1, owner 2026-12-01): wool, fleece and hair by
//! animal, flax, hemp, ramie, cotton and silk cocoons, as `Stock::Fibre`
//! pieces by grams with quality, which Tailoring's Cards and Spindle make into
//! thread (PR 3). Each fibre's traits from the research (how well it spins,
//! weaves and dyes, whether it fulls and felts) are data for those rules.
//! Shearing and growing wait for the gathering plan: tailors sell it.
//! Research: `docs/context/research-tailoring.md`.

mod kind;
mod traits;

pub use kind::Fibre;
pub use traits::Ease;

#[cfg(test)]
mod tests;
