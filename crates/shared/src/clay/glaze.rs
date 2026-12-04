//! `Glaze`: the glazes a potter sells ready mixed (`ItemKind::Glaze`, a pot,
//! counted without quality, stacking by glaze), and their form.

use serde::{Deserialize, Serialize};

use crate::herb::Rgb;
use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Shape};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::rng::Seed;

/// A glaze (the research's table). Ash and salt glazes are the Ash and Salt
/// items themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Glaze {
    /// Lead oxide: glossy, amber, or green with copper; fired low.
    Lead,
    /// Lead glaze made opaque white with tin (maiolica, delftware).
    Tin,
    /// Iron in a glaze fired hot and reduced: grey-green, on stoneware or
    /// porcelain only.
    Celadon,
}

impl Glaze {
    pub const ALL: [Self; 3] = [Self::Lead, Self::Tin, Self::Celadon];

    /// Its name as an item ("Lead Glaze").
    pub fn name(self) -> &'static str {
        match self {
            Self::Lead => "Lead Glaze",
            Self::Tin => "Tin Glaze",
            Self::Celadon => "Celadon Glaze",
        }
    }

    /// The fired glaze's colour, for pictures.
    pub fn colour(self) -> Rgb {
        match self {
            Self::Lead => Rgb(190, 140, 60),
            Self::Tin => Rgb(240, 238, 228),
            Self::Celadon => Rgb(150, 180, 150),
        }
    }

    /// Whether it fires on a body: celadon only on stoneware or porcelain.
    pub fn suits(self, body: Material) -> bool {
        match self {
            Self::Celadon => matches!(body, Material::Stoneware | Material::Porcelain),
            _ => true,
        }
    }

    /// What one pot weighs, in grams.
    pub fn grams(self) -> u32 {
        500
    }

    /// Fine units a kilogram (Claude's first guesses).
    pub fn per_kg(self) -> u64 {
        match self {
            Self::Lead => 8_000,
            Self::Tin => 20_000,
            Self::Celadon => 30_000,
        }
    }

    /// How often a potter has it.
    pub fn often(self) -> u64 {
        match self {
            Self::Lead => 60,
            Self::Tin => 25,
            Self::Celadon => 15,
        }
    }
}

/// Which glaze: pots of the same one stack.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GlazeForm {
    pub glaze: Glaze,
}

impl GlazeForm {
    /// Its name ("Lead Glaze").
    pub fn name(&self) -> String {
        self.glaze.name().to_owned()
    }

    /// One cell.
    pub fn shape(&self) -> Shape {
        Shape::rectangle(1, 1)
    }

    /// What one weighs.
    pub fn grams(&self) -> u32 {
        self.glaze.grams()
    }
}

/// A glaze rolled from `seed`, the commoner more often.
pub fn dev_glaze(seed: Seed) -> Glaze {
    let options: Vec<_> = (Glaze::ALL.into_iter())
        .map(|glaze| (glaze, glaze.often()))
        .collect();
    seed.derive("dev glaze").rng().pick_weighted(&options)
}

/// `count` pots of `glaze`, counted, without quality.
pub fn new_glaze(glaze: Glaze, count: u32, id: Id, made_at: Option<MadeAt>) -> Item {
    let mut item = Item::new(id, ItemKind::Glaze);
    item.count = count.max(1);
    item.made_at = made_at;
    item.form = Some(ItemForm::Glaze(GlazeForm { glaze }));
    item
}

impl Item {
    /// Which glaze it is, if it is one.
    pub fn glaze(&self) -> Option<&GlazeForm> {
        match &self.form {
            Some(ItemForm::Glaze(glaze)) => Some(glaze),
            _ => None,
        }
    }
}
