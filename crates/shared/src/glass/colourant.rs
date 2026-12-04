//! `Colourant`: the metal oxides that colour glass and glazes, bought from a
//! glassworks or a potter (`ItemKind::Colourant`, counted without quality,
//! stacking by colourant), and their form.

use serde::{Deserialize, Serialize};

use super::GlassColour;
use crate::herb::Rgb;
use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Shape};
use crate::item_form::ItemForm;
use crate::rng::Seed;

/// A colourant (the research's table): a pinch colours a whole melt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Colourant {
    /// Zaffre, roasted cobalt ore: royal blue.
    Cobalt,
    /// Copper scale: turquoise in glass, green in a lead glaze.
    CopperOxide,
    /// Manganese ("glassmaker's soap"): clears glass, or purple in more.
    Manganese,
    /// Iron oxide with sulphur: amber in glass, celadon's grey-green.
    IronOxide,
    /// Tin ash: opaque white glass and glaze.
    TinOxide,
    /// Antimony: opaque white or, with lead, yellow.
    Antimony,
}

impl Colourant {
    pub const ALL: [Self; 6] = [
        Self::Cobalt,
        Self::CopperOxide,
        Self::Manganese,
        Self::IronOxide,
        Self::TinOxide,
        Self::Antimony,
    ];

    /// Its name ("Copper Oxide").
    pub fn name(self) -> &'static str {
        match self {
            Self::Cobalt => "Cobalt",
            Self::CopperOxide => "Copper Oxide",
            Self::Manganese => "Manganese",
            Self::IronOxide => "Iron Oxide",
            Self::TinOxide => "Tin Oxide",
            Self::Antimony => "Antimony",
        }
    }

    /// The glass it colours a melt (manganese in a little clears it, PR 2).
    pub fn glass(self) -> GlassColour {
        match self {
            Self::Cobalt => GlassColour::Blue,
            Self::CopperOxide => GlassColour::Turquoise,
            Self::Manganese => GlassColour::Purple,
            Self::IronOxide => GlassColour::Amber,
            Self::TinOxide | Self::Antimony => GlassColour::OpaqueWhite,
        }
    }

    /// What the powder looks like, for its picture.
    pub fn colour(self) -> Rgb {
        match self {
            Self::Cobalt => Rgb(40, 50, 110),
            Self::CopperOxide => Rgb(40, 40, 36),
            Self::Manganese => Rgb(50, 40, 44),
            Self::IronOxide => Rgb(140, 50, 30),
            Self::TinOxide => Rgb(236, 236, 228),
            Self::Antimony => Rgb(170, 172, 178),
        }
    }

    /// What one pouch weighs, in grams.
    pub fn grams(self) -> u32 {
        50
    }

    /// Fine units a kilogram (Claude's first guesses): cobalt dearest.
    pub fn per_kg(self) -> u64 {
        match self {
            Self::Cobalt => 200_000,
            Self::CopperOxide => 20_000,
            Self::Manganese => 15_000,
            Self::IronOxide => 5_000,
            Self::TinOxide => 40_000,
            Self::Antimony => 30_000,
        }
    }

    /// How often a shop has it.
    pub fn often(self) -> u64 {
        match self {
            Self::IronOxide | Self::CopperOxide | Self::Manganese => 25,
            Self::TinOxide => 12,
            Self::Antimony => 8,
            Self::Cobalt => 5,
        }
    }
}

/// Which colourant: items of the same one stack.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ColourantForm {
    pub colourant: Colourant,
}

impl ColourantForm {
    /// Its name ("Cobalt").
    pub fn name(&self) -> String {
        self.colourant.name().to_owned()
    }

    /// One cell.
    pub fn shape(&self) -> Shape {
        Shape::rectangle(1, 1)
    }

    /// What one weighs.
    pub fn grams(&self) -> u32 {
        self.colourant.grams()
    }
}

/// A colourant rolled from `seed`, the commoner more often (Give Item's and
/// shops').
pub fn dev_colourant(seed: Seed) -> Colourant {
    let options: Vec<_> = (Colourant::ALL.into_iter())
        .map(|colourant| (colourant, colourant.often()))
        .collect();
    seed.derive("dev colourant").rng().pick_weighted(&options)
}

/// `count` of `colourant`, counted, without quality.
pub fn new_colourant(colourant: Colourant, count: u32, id: Id, made_at: Option<MadeAt>) -> Item {
    let mut item = Item::new(id, ItemKind::Colourant);
    item.count = count.max(1);
    item.made_at = made_at;
    item.form = Some(ItemForm::Colourant(ColourantForm { colourant }));
    item
}

impl Item {
    /// Which colourant it is, if it is one.
    pub fn colourant(&self) -> Option<&ColourantForm> {
        match &self.form {
            Some(ItemForm::Colourant(colourant)) => Some(colourant),
            _ => None,
        }
    }
}
