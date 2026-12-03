//! `SheathForm`: one holder as made: which, how long, what it is made of, and
//! so its name, cells and weight.

use serde::{Deserialize, Serialize};

use super::Hanger;
use crate::creature::Size;
use crate::item::Shape;
use crate::material::Material;

/// Grams of leather a millimetre of a sheath or scabbard takes, both sides
/// and the welt; a wooden core adds its own.
const LEATHER_PER_METRE: u32 = 350;
const CORE_PER_METRE: u32 = 300;
/// A frog's leather loop and strap, whatever its length.
const FROG_GRAMS: u32 = 60;

/// What one holder is like, rolled once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SheathForm {
    pub hanger: Hanger,
    /// The longest blade it takes, in mm (a frog: the longest haft), at an
    /// ordinary person's scale, as a weapon's lengths are.
    pub length: u16,
    /// The leather it is made of, or covered in.
    pub leather: Material,
    /// A wooden core under the leather (sheaths and scabbards only).
    pub wood: Option<Material>,
    /// Its metal fittings: a locket and chape, or a frog's hanger.
    pub fittings: Option<Material>,
}

impl SheathForm {
    /// "Leather Sheath", "Wooden Scabbard", "Brass-fitted Scabbard", "Iron
    /// Hanger".
    pub fn name(&self) -> String {
        let noun = self.hanger.noun();
        match (self.fittings, self.wood, self.hanger) {
            (Some(metal), _, Hanger::Frog) => format!("{} Hanger", metal.name()),
            (Some(metal), ..) => format!("{}-fitted {noun}", metal.name()),
            (None, Some(_), _) => format!("Wooden {noun}"),
            (None, None, _) => format!("{} {noun}", self.leather.name()),
        }
    }

    /// Its cells: a frog's one, a sheath's or scabbard's one a 20 cm of its
    /// length, as a weapon's (`blade`).
    pub fn shape(&self) -> Shape {
        match self.hanger {
            Hanger::Frog => Shape::rectangle(1, 1),
            _ => {
                let cells = u32::from(self.length).div_ceil(200).clamp(1, 8);
                Shape::rectangle(1, cells as u8)
            }
        }
    }

    /// What it weighs at an ordinary size, in grams: its leather, a core and
    /// fittings.
    pub fn grams(&self) -> u32 {
        let length = u32::from(self.length);
        let leather = match self.hanger {
            Hanger::Frog => FROG_GRAMS,
            _ => length * LEATHER_PER_METRE / 1000,
        };
        let core = self.wood.map_or(0, |_| length * CORE_PER_METRE / 1000);
        let fittings = match (self.fittings, self.hanger) {
            (None, _) => 0,
            (Some(_), Hanger::Sheath) => 40,
            (Some(_), Hanger::Scabbard) => 120,
            (Some(_), Hanger::Frog) => 100,
        };
        leather + core + fittings
    }

    /// What it weighs made at this size: by its volume, as a weapon's.
    pub fn grams_at(&self, size: Size) -> u32 {
        let quarters = u64::from(size.quarters());
        (u64::from(self.grams()) * quarters * quarters * quarters / 64) as u32
    }

    /// Every material in it, the leather first: what it is worth.
    pub fn materials(&self) -> impl Iterator<Item = Material> {
        std::iter::once(self.leather)
            .chain(self.wood)
            .chain(self.fittings)
    }
}
