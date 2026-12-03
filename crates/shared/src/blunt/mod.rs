//! Blunt and flexible weapons: clubs, maces, hammers, flails, chain weapons,
//! staves, short sticks, whips and knuckledusters (blunt weapons plan PR 1).
//! Only fully blunt weapons (and whips) are here: a rigid head cutting more
//! than 10% is a blade. A form is rolled once, within a row of the table, in a
//! cell the size grid allows, and named from what it turned out like, as
//! blades are. See `docs/context/shared/blunt.md`.

mod cells;
mod ensnare;
mod family;
mod fittings;
mod form;
mod names;
mod parts;
mod properties;
mod roll;
mod split;
mod table;
mod weight;
mod within;
mod wooden;

pub use crate::noise::Loudness;
pub use ensnare::{Snare, WRAP_PER_MILLE, wrap_per_mille};
pub use family::Family;
pub use fittings::{Fitting, Fittings};
pub use form::BluntForm;
pub use names::{generic_names, head_materials, named_weapons, tool_names, weapon_names};
pub use parts::{Back, Build, Decoration, Face, Head, Hidden, Join, Section, Taper, Top};
pub use roll::{
    Rolled, commission_blunt, roll_blunt, roll_blunt_at, roll_blunt_at_within, roll_blunt_within,
};
pub use split::{MOST_RIGID_CUT, Shares};

// What the files here share, as `super::...`.
use crate::material::Material;
use cells::{
    CELL_LENGTH, CELLS, SCALED_PERCENT_LARGE, SCALED_PERCENT_SMALL, Span, carried, cell_of,
    overlap, within,
};

#[cfg(test)]
mod ensnare_tests;
#[cfg(test)]
mod tests;
