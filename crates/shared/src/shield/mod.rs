//! Shields as items (shields plan PR 1): bucklers, round shields, kite and
//! heater shields, and body shields, each held in one hand (owner,
//! 2026-12-01). A form is rolled once from a design's row and kept: its
//! outline and size from the grids in steps of 5 cm, then its construction,
//! materials, rim, boss, grip, extras and paint. What it weighs, the cells it
//! takes, the Strength it asks and how much of a body it covers are worked
//! out from it. See `docs/context/shared/shield.md`.

mod bash;
mod construction;
mod cover;
mod design;
mod family;
mod form;
mod grid;
mod hollow;
mod outline;
mod paint;
mod parts;
mod placed;
mod roll;
mod sling;
mod strength;
mod table;
mod weight;
mod wooden;

pub use bash::{EXTRA_STAB, MOST_BASH_STAB, SPIKED_BOSS_STAB};
pub use construction::Construction;
pub use cover::{MOST_COVER, cover_of};
pub use design::Design;
pub use family::Family;
pub use form::ShieldForm;
pub use grid::{GRIDS, Grid, STEP_CM, Width, grid_of};
pub use hollow::{HOLLOW_CELLS, HOLLOW_TAKES};
pub use outline::Outline;
pub use paint::{Paint, Pattern};
pub use parts::{Boss, Extra, Extras, Facing, Grip, Profile, Rim};
pub use placed::{CROUCHED, PLACING_TICKS, PlacedShield, SET_AHEAD, SHELTER_DEPTH};
pub use roll::{main_materials, roll_any_shield, roll_design, roll_shield};
pub use sling::{
    SLUNG_AGILITY_PERCENT, SLUNG_FRONT_LOSS, SLUNG_MOVE_PERCENT, SLUNG_SHARE, by_cover, slung_cover,
};
pub use wooden::{WOODEN_CONSTRUCTIONS, roll_wooden, wooden_designs};

/// Every design, in the order they are rolled from.
pub fn designs() -> impl Iterator<Item = Design> {
    table::rows().map(|row| row.design)
}

/// The designs that are rolled (not only names), each with its outline,
/// heights and widths, for the wiki and tests.
pub fn rolled_designs() -> impl Iterator<Item = (Design, Outline, (u16, u16), Width)> {
    (table::rows())
        .filter(|row| row.weight > 0)
        .map(|row| (row.design, row.outline, row.height, row.width))
}

#[cfg(test)]
mod hollow_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wooden_tests;
