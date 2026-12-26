//! Parts taken as items: `ItemKind::Meat` for cuts, `ItemKind::AnimalPart`
//! for the rest, each with a `ButcheredForm` saying the animal, the piece,
//! its name as taken and its weight. Each its own item, with quality; hides
//! rotting and curing come with production later. A dragon's scales are taken
//! as stock (`shared::stock`), ready for Smithing.

use serde::{Deserialize, Serialize};

use super::{CorpsePart, Piece};
use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Quality, Shape};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::stock::{self, Stock, StockForm};

/// What a part taken from a corpse is.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ButcheredForm {
    /// The animal's key (`livestock::Carcass::of_key`).
    pub animal: String,
    pub piece: Piece,
    /// Its name as taken ("Wolf Haunch", "Cattle Liver").
    pub name: String,
    pub grams: u32,
    /// The animal's coat (or skin) colour, as its corpse kept it (`Corpse::coat`):
    /// a hide, hair or fleece is drawn in it. None in older saves.
    #[serde(default)]
    pub coat: Option<[u8; 3]>,
}

impl ButcheredForm {
    /// The cells it takes up, by its weight: a hide spread wider.
    pub fn shape(&self) -> Shape {
        let grams = self.grams;
        match self.piece {
            Piece::Hide if grams > 5_000 => Shape::rectangle(3, 3),
            Piece::Hide => Shape::rectangle(2, 2),
            _ if grams <= 300 => Shape::rectangle(1, 1),
            _ if grams <= 2_000 => Shape::rectangle(2, 1),
            _ if grams <= 10_000 => Shape::rectangle(2, 2),
            _ => Shape::rectangle(3, 2),
        }
    }
}

/// A part taken from an animal with key `animal` and coat colour `coat`,
/// named `name`, at `quality`, as one new item with id `id`: never magical,
/// blessed or cursed.
pub fn new_part_item(
    (animal, coat): (&str, Option<[u8; 3]>),
    part: &CorpsePart,
    (name, quality): (String, Quality),
    id: Id,
    made_at: Option<MadeAt>,
) -> Item {
    if part.piece == Piece::Other(DRAGON_SCALES.to_owned()) {
        return dragon_scales(part.grams, quality, id, made_at);
    }
    let kind = if part.piece.is_meat() {
        ItemKind::Meat
    } else {
        ItemKind::AnimalPart
    };
    let mut item = Item::new(id, kind);
    item.quality = Some(quality);
    item.made_at = made_at;
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: animal.to_owned(),
        piece: part.piece.clone(),
        name,
        grams: part.grams,
        coat,
    }));
    item
}

/// The key of dragons' scales in the table of parts (`livestock/parts.ron`).
pub(super) const DRAGON_SCALES: &str = "dragon_scales";

/// Dragon scales as stock, no more than one piece of it holds.
fn dragon_scales(grams: u32, quality: Quality, id: Id, made_at: Option<MadeAt>) -> Item {
    let form = StockForm {
        stock: Stock::DragonScales,
        material: Material::DragonScale,
        source: None,
        weave: None,
        grams: grams.min(Stock::DragonScales.most_grams()),
        wood: None,
        pattern: None,
        textile: None,
    };
    stock::new_item(form, quality, id, made_at)
}

impl Item {
    /// What part of an animal it is, if it was taken from a corpse.
    pub fn butchered(&self) -> Option<&ButcheredForm> {
        match &self.form {
            Some(ItemForm::Butchered(form)) => Some(form),
            _ => None,
        }
    }
}
