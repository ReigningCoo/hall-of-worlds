//! Wooden furniture carried as items (woodwork plan PR 6, owner 2026-12-01):
//! a kind of item for each kind of piece (`designs.rs`), a form saying its
//! design, size and wood (`form.rs`), its weight (`weight.rs`) and how one
//! is rolled (`roll.rs`); placed pieces drawn in the nearest model wood
//! (`wood.rs`). Woodwork makes them; placing them is the server's.

mod designs;
mod form;
mod placed;
mod roll;
mod weight;
mod wood;

pub use designs::{FURNITURE_KINDS, designs, has_sizes, kind_of, sizes};
pub use form::{FurnitureForm, design_name};
pub use placed::PlacedPiece;
pub use roll::furniture_to;

#[cfg(test)]
mod tests;
