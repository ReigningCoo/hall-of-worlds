//! Garments' own options asked by a design (tailoring plan PR 3b, owner
//! 2026-12-04): their names and tools (`GarmentOpt`), what is asked
//! (`GarmentAsk`) and the picker every garment's roll goes through
//! (`Picker`), shared by clothes and underclothes.

mod asked;
mod opt;
mod picker;

pub use asked::{GarmentAsk, MOST_ASKED};
pub use opt::GarmentOpt;
pub use picker::{Offer, Picker};

#[cfg(test)]
mod tests;
