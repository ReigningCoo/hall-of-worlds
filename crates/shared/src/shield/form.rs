//! `ShieldForm`: one shield as made, its name and the cells it takes.

use serde::{Deserialize, Serialize};

use super::table::row;
use super::{
    Boss, Construction, Design, Extras, Facing, Family, Grip, Outline, Paint, Profile, Rim,
};
use crate::item::{MAX_SHAPE_SIDE, Shape};
use crate::material::Material;

/// What one shield is like, rolled once. Sizes are whole cm in steps of 5,
/// at an ordinary person's scale: an item's size goes on top (`grams_at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShieldForm {
    pub design: Design,
    /// Top to bottom as held, in cm (a round one's diameter).
    pub height: u16,
    /// Across, in cm, flat (a curved one's face is wider round).
    pub width: u16,
    pub construction: Construction,
    /// Its face's main material: the wood, hide, rattan or metal.
    pub main: Material,
    pub facing: Facing,
    pub rim: Rim,
    pub boss: Boss,
    pub grip: Grip,
    /// A strap to sling it by (shields on the back, later).
    pub guige: bool,
    pub profile: Profile,
    pub extras: Extras,
    /// How many darts its hollow holds (0 for none; ranged's holders, later).
    pub darts: u8,
    pub paint: Paint,
    /// Made at another size by a roll, so called by its generic name.
    pub generic_only: bool,
    /// Worn on the back rather than held (shields plan PR 6, `sling.rs`):
    /// where it is, not what it is like, so set by wearing, never rolled.
    #[serde(default)]
    pub slung: bool,
    /// Standing on the ground facing this way (shields plan PR 8,
    /// `placed.rs`): set by placing it, never rolled, cleared on taking it up.
    #[serde(default)]
    pub placed: Option<crate::facing::Heading>,
}

/// A cell of a grid holds this many cm of a shield.
const CM_PER_CELL: u16 = 25;

impl ShieldForm {
    /// Which Defence leaf it trains and defends by.
    pub fn family(&self) -> Family {
        self.design.family()
    }

    pub fn outline(&self) -> Outline {
        row(self.design).outline
    }

    /// What it is called: its design's name, or its generic one if scaled.
    pub fn name(&self) -> &'static str {
        match self.generic_only {
            true => self.design.generic().name(),
            false => self.design.name(),
        }
    }

    /// The cells it takes at its ordinary size, an item's size going on top:
    /// a cell for each 25 cm across and down, rounded.
    pub fn shape(&self) -> Shape {
        let cells = |cm: u16| {
            let cells = (cm + CM_PER_CELL / 2) / CM_PER_CELL;
            cells.clamp(1, u16::from(MAX_SHAPE_SIDE)) as u8
        };
        Shape::rectangle(cells(self.width), cells(self.height))
    }
}
