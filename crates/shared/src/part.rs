//! Smithing's part items (smithing plan PR 5): pieces of metal a smith makes
//! for other crafts to join, each carrying its metal, quality and any quench
//! bonus (`Item::quality`, `Item::quenched`) into what it is joined to.
//! Buckles and rivets for Leatherwork; weapon heads, arrowheads, bolt heads,
//! cask hoops, steel crossbow prods and fittings for Woodwork's Joinery.
//! A weapon head and a prod carry the whole weapon they become (`Fitted`),
//! shaped at the anvil, so hafting only adds the wood. One `ItemKind` a part,
//! its form (`ItemForm::Part`) saying the rest.

mod choices;
mod design;
mod fitted;
mod form;
mod grams;
mod roll;

pub use choices::part_choices;
pub use design::{BuckleShape, Fitting, HeadOf, PartDesign, designs};
pub use fitted::Fitted;
pub use form::PartForm;
pub use roll::{PART_KINDS, batch, dev_metal, metals, part_to};

#[cfg(test)]
mod tests;
