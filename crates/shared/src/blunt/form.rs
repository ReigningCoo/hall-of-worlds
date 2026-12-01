//! `BluntForm`: one blunt weapon as it was made, its name, cells, hands and
//! loudness.

use serde::{Deserialize, Serialize};

use super::table::{Row, rows};
use super::{
    Back, Build, CELL_LENGTH, Decoration, Face, Family, Fittings, Head, Hidden, Join, Loudness,
    Section, Taper, Top, carried, cell_of,
};
use crate::blade::Hands;
use crate::item::{MAX_SHAPE_SIDE, Shape};
use crate::material::{Category, Material};

/// What one blunt weapon is like. Lengths are whole millimetres at the size
/// of an ordinary person's weapon, an item's own size going on top. What
/// `head` and `handle` measure goes by the build (`Build`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BluntForm {
    pub family: Family,
    pub build: Build,
    pub head: u16,
    pub handle: u16,
    /// The head's cross-section, in mm² (a lash's, one tail's).
    pub girth: u16,
    /// The haft's or cord's thickness, in mm.
    pub thickness: u16,
    pub head_kind: Head,
    pub face: Face,
    pub flanges: u8,
    /// Spikes or studs on a head that has none of its own.
    pub spikes: bool,
    pub top: Top,
    pub back: Back,
    pub section: Section,
    pub taper: Taper,
    pub join: Join,
    /// Pieces: a sectional staff's or a chain whip's.
    pub sections: u8,
    /// Heads on a join or cord, or a whip's tails.
    pub tails: u8,
    pub hands: Hands,
    pub fittings: Fittings,
    pub hidden: Hidden,
    pub head_material: Material,
    pub haft_material: Material,
    pub decoration: Decoration,
    /// Scaled by a roll, so too unusual to count as any specific weapon: only
    /// its generic name. One made on request at another size keeps its name.
    pub generic_only: bool,
}

impl BluntForm {
    /// The most specific name of its family that fits it, or else the generic
    /// name for its size.
    pub fn name(&self) -> &'static str {
        if self.generic_only {
            return self.generic_name();
        }
        match self.named_row() {
            Some(row) => row.name,
            None => self.generic_name(),
        }
    }

    /// Whether its name is a work tool's (a hammer, pickaxe, crowbar,
    /// shovel...), a weapon until it is a real tool too.
    pub fn is_tool(&self) -> bool {
        self.named_row().is_some_and(|row| row.tool)
    }

    /// The specific row its name comes from, if any.
    fn named_row(&self) -> Option<&'static Row> {
        if self.generic_only {
            return None;
        }
        // Equally specific names go to the one earlier in the table, the better known.
        let fitting = (rows().enumerate())
            .filter(|(_, row)| !row.generic && row.fits(self))
            .max_by_key(|(place, row)| (row.specifics(), std::cmp::Reverse(*place)));
        fitting.map(|(_, row)| row)
    }

    fn generic_name(&self) -> &'static str {
        match cell_of(self.build, self.head, self.handle) {
            Some(cell) => cell.generic,
            None => "Club",
        }
    }

    pub fn two_handed(&self) -> bool {
        self.hands == Hands::Two
    }

    /// The cells it takes at its ordinary size, an item's size going on top.
    pub fn shape(&self) -> Shape {
        let length = carried(self.build, self.head, self.handle, self.sections) as u32;
        let long = (length + CELL_LENGTH / 2) / CELL_LENGTH;
        let long = long.clamp(1, MAX_SHAPE_SIDE as u32) as u8;
        let wide = match self.build {
            Build::Side => self.head >= 150,
            Build::Thickened | Build::Top => self.girth >= 4000,
            Build::Lash => self.head >= 1500,
            Build::Cord => self.handle >= 3000,
            Build::Shaft | Build::Joined | Build::Hand => false,
        };
        Shape::rectangle(if wide { 2 } else { 1 }, long)
    }

    /// How loud its blows are: a whip's crack loud, lead in leather or a
    /// cord's weight near silent, wood, bone and leather quiet, metal ordinary.
    pub fn loudness(&self) -> Loudness {
        match (self.build, self.head_kind) {
            (Build::Lash, Head::Rods) => Loudness::Ordinary,
            (Build::Lash, _) if self.head < 300 => Loudness::Quiet,
            (Build::Lash, _) => Loudness::Loud,
            (_, Head::Sap) => Loudness::Silent,
            (Build::Cord, _) if self.join == Join::Rope => Loudness::Silent,
            _ => match self.head_material.category() {
                Category::Metal => Loudness::Ordinary,
                _ => Loudness::Quiet,
            },
        }
    }
}
