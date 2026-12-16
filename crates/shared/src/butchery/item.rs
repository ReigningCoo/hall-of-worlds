//! Parts taken as items: `ItemKind::Meat` for cuts, `ItemKind::AnimalPart`
//! for the rest, each with a `ButcheredForm` saying the animal, the piece,
//! its name as taken and its weight. Each its own item, with quality; hides
//! rotting and curing come with production later.

use serde::{Deserialize, Serialize};

use super::{CorpsePart, Piece};
use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Quality, Shape};
use crate::item_form::ItemForm;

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

impl Item {
    /// What part of an animal it is, if it was taken from a corpse.
    pub fn butchered(&self) -> Option<&ButcheredForm> {
        match &self.form {
            Some(ItemForm::Butchered(form)) => Some(form),
            _ => None,
        }
    }
}
