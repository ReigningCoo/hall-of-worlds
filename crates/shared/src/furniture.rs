//! Furniture in sites' rooms: tables, chairs and benches of wood or stone,
//! and furniture with places (`places.rs`: crafting benches, cask racks),
//! candles on tables and booths of settles (`booth.rs`), games tables,
//! standing barrels, crates and sacks (`clutter.rs`, `seated.rs`), beds
//! (`bed.rs`) and chests and wardrobes (`shared::chest`).
//!
//! Pieces are kept on `dungeon::Level` (as doors are) and sent with its cells.
//! They never block: crossing a table takes `TABLE_COST_PER_MILLE` of the time,
//! a seat `SEAT_COST_PER_MILLE`, so routes go round them (`movement::LevelWay`).
//! Material and style are only for models, never named to players. Placed by
//! `furnish` at the end of `site::Site::level`, from hashes of the site's seed,
//! so generators and their versions are untouched.

// Split into files (`cargo xtask lint` keeps files small).
mod bed;
mod booth;
mod candles;
mod carried;
mod clutter;
mod fire;
mod free;
mod material;
mod piece;
pub(crate) mod place;
mod places;
mod seated;
mod shape;
mod strip_inns;
mod style;

pub use bed::Bed;
pub use booth::booth;
pub use candles::Candles;
pub use carried::{
    FURNITURE_KINDS, FurnitureForm, PlacedPiece, design_name, designs, furniture_to, has_sizes,
    kind_of, sizes,
};
pub use clutter::{Barrel, Crates, Sacks};
pub use fire::FIRE_HARM;
pub use free::{free_for_bench, takes_furniture};
pub use material::{Material, Stone, Wood};
pub use piece::{ASTROLABE_LENGTH, Furniture, Piece, SEAT_COST_PER_MILLE, TABLE_COST_PER_MILLE};
pub use place::{Setting, furnish};
pub use places::{Held, Holder};
pub use seated::{barrel_table, games_table};
pub use shape::footprint;
pub use style::{BenchStyle, ChairStyle, TableStyle};

#[cfg(test)]
mod tests;
