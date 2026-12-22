//! Saved Areas (saved areas plan PR 1): static, hand-editable snapshots of a
//! place, a site's levels or a square of wilderness, with what lies in it and
//! who is there. Kept as RON files in the repo's `dev_areas/` and loaded for
//! dev runs like a Dev Area, never written back unless saved over on purpose.
//!
//! The map is kept as rows of text, one letter a cell (`legend`), so a wall
//! can be moved by editing a line; everything else is plain serde data, and
//! every field but the cells may be left out of a hand-written file.
//! `Site::from_saved` makes a site of one, its levels exactly as stored.

mod area;
mod check;
mod clear;
mod crop;
mod error;
mod from_level;
mod heights;
mod legend;
mod level;
mod mobs;
mod move_on;
mod rooms;
mod text;
mod things;
mod to_level;

pub use area::{DEFAULT_SQUARE, SAVED_AREA_VERSION, SQUARE_SIZES, SavedArea};
pub use error::AreaError;
pub use legend::{cell_mark, standard_cell};
pub use level::SavedLevel;
pub use mobs::AreaMob;
pub use things::{SavedThings, TreeState};

#[cfg(test)]
mod check_tests;
#[cfg(test)]
mod move_on_tests;
#[cfg(test)]
mod tests;
