//! What plain made things are made of (glass and pottery plan PR 1, owner
//! 2026-12-01): the apparatus and tools with no form of their own (the
//! Retort, Alembic and Pelican of glass, the Cupel and the smith's Crucible
//! of fired clay, the Mortar and Pestle, the kitchen Bowl), and through
//! their own forms vessels (`vessel::VesselForm::material`) and bottles
//! (`potion::BottleForm::material`). Each kind has a usual material, which
//! older saves and anything not made otherwise are; a `WareForm` is kept
//! only for another one, so a usual one stacks and looks as before. Open to
//! every craft: any material of the categories a kind may be made in
//! (Woodwork's wooden bowls, Smithing's pewter, Pottery's stoneware).

mod finish;
mod form;
mod kinds;

pub use finish::Finish;
pub use form::{WareForm, ware_to};
pub use kinds::{materials_in, vessel_materials};

#[cfg(test)]
mod tests;
