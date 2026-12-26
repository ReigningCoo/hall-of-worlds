//! `StockForm`: what one piece of stock is (`ItemForm::Stock`), its name and
//! its cells.

use serde::{Deserialize, Serialize};

use super::Stock;
use crate::clothing::Weave;
use crate::fibre::Fibre;
use crate::glass::GlassColour;
use crate::item::{Item, Shape};
use crate::item_form::ItemForm;
use crate::livestock::Carcass;
use crate::material::Material;
use crate::smithing::Pattern;
use crate::tailoring::Textile;
use crate::woodwork::WoodCut;

/// One piece of stock: which, of what, from which animal, how woven, and what
/// it weighs.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StockForm {
    pub stock: Stock,
    /// The metal, tannage, fibre or wood.
    pub material: Material,
    /// Leather's animal, by key (`livestock::Carcass::of_key`), or raw fibre's
    /// fibre (`fibre::Fibre::of_key`), or glass's colour
    /// (`glass::GlassColour::of_key`); none for the rest.
    #[serde(default)]
    pub source: Option<String>,
    /// Cloth's weave; none for the rest.
    #[serde(default)]
    pub weave: Option<Weave>,
    /// What this piece weighs, in grams.
    pub grams: u32,
    /// A plank's cut and green clock (woodwork plan PR 2): none for the rest,
    /// and for shop planks and older saves, which are seasoned Boards.
    #[serde(default)]
    pub wood: Option<WoodCut>,
    /// An ingot's pattern when two metals were welded and folded into it
    /// (smithing plan PR 2): none for the rest and older saves.
    #[serde(default)]
    pub pattern: Option<Pattern>,
    /// What tailoring did to fibre, thread or cloth (tailoring plan PR 3):
    /// none for the rest, shop stock and older saves.
    #[serde(default)]
    pub textile: Option<Textile>,
}

impl StockForm {
    /// An ingot's metal when it is all one metal, not pattern-welded.
    pub fn plain_ingot(&self) -> Option<Material> {
        (self.stock == Stock::Ingot && self.pattern.is_none()).then_some(self.material)
    }

    /// What it is called: "Iron Ingot", "Pattern-welded Steel Ingot", "Cow
    /// Suede", "Silk Velvet Cloth", "Wool Thread", "Oak Plank" (a Board),
    /// "Yew Stave", "Ash Shaft", "Sheep's Wool" (raw fibre).
    pub fn name(&self) -> String {
        let plain = self.plain_name();
        let words = self
            .textile
            .as_ref()
            .map(Textile::words)
            .unwrap_or_default();
        match words.is_empty() {
            true => plain,
            false => format!("{} {plain}", words.join(" ")),
        }
    }

    /// Its name without tailoring's words: a narrow band "Wool Band".
    fn plain_name(&self) -> String {
        let material = self.material.name();
        match self.stock {
            Stock::Ingot => match self.pattern {
                Some(_) => format!("Pattern-welded {material} Ingot"),
                None => format!("{material} Ingot"),
            },
            Stock::Leather => match self.animal() {
                Some(animal) => format!("{animal} {material}"),
                None => material.to_owned(),
            },
            Stock::Cloth => {
                let cloth = match self.textile.as_ref().is_some_and(|textile| textile.narrow) {
                    true => "Band",
                    false => "Cloth",
                };
                match self.weave.and_then(|weave| weave.name()) {
                    Some(weave) => format!("{material} {weave} {cloth}"),
                    None => format!("{material} {cloth}"),
                }
            }
            Stock::Thread => format!("{material} Thread"),
            // "Emery", "Diamond Dust".
            Stock::Abrasive => material.to_owned(),
            // "Green Glass", "Opaque White Glass".
            Stock::Glass => match self.glass_colour() {
                Some(colour) => format!("{} Glass", colour.name()),
                None => "Glass".to_owned(),
            },
            // "Stoneware Clay".
            Stock::Clay => format!("{material} Clay"),
            Stock::DragonScales => "Dragon Scales".to_owned(),
            Stock::Fibre => match self.fibre() {
                Some(fibre) => fibre.name().to_owned(),
                None => format!("Raw {material}"),
            },
            Stock::Plank => {
                let cut = self.wood.unwrap_or_default().blank;
                format!("{material} {}", cut.word())
            }
        }
    }

    /// Leather's animal as its leather is named ("Cow" for cattle, from the
    /// hide's "cow leather"), if the table knows it.
    fn animal(&self) -> Option<String> {
        let hide = Carcass::of_key(self.source.as_deref()?)?.hide?;
        let words: Vec<&str> = hide.cured.split_whitespace().collect();
        let (_, animal) = words.split_last()?;
        let capital = |word: &&str| {
            let mut letters = word.chars();
            let first = letters.next().map(|c| c.to_uppercase().collect::<String>());
            first.unwrap_or_default() + letters.as_str()
        };
        (!animal.is_empty()).then(|| animal.iter().map(capital).collect::<Vec<_>>().join(" "))
    }

    /// Raw fibre's fibre, if it is raw fibre the table knows.
    pub fn fibre(&self) -> Option<Fibre> {
        match self.stock {
            Stock::Fibre => Fibre::of_key(self.source.as_deref()?),
            _ => None,
        }
    }

    /// Glass's colour, if it is glass of a colour the table knows.
    pub fn glass_colour(&self) -> Option<GlassColour> {
        match self.stock {
            Stock::Glass => GlassColour::of_key(self.source.as_deref()?),
            _ => None,
        }
    }

    /// The cells it takes, by its grams.
    pub fn shape(&self) -> Shape {
        self.stock.shape(self.grams)
    }
}

impl Item {
    /// Which piece of stock it is, if it is stock.
    pub fn stock(&self) -> Option<&StockForm> {
        match &self.form {
            Some(ItemForm::Stock(stock)) => Some(stock),
            _ => None,
        }
    }
}
