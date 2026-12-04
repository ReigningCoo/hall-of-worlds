//! A piece of wood stock as an item (`stock::Stock::Plank` with a
//! `WoodCut`), and the kindling offcuts come back as (owner: offcuts back as
//! Kindling of the wood).

use super::{Blank, WoodCut};
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::material::Material;
use crate::stock::{Stock, StockForm, new_item};
use crate::woodcutting::{KINDLING_GRAMS, new_kindling};

/// Pieces under this many grams are swept up with the offcuts.
pub const LEAST_PIECE_GRAMS: u32 = 100;

/// A new piece of `wood` cut as `blank`, weighing `grams`, green from
/// `green_day` (none: seasoned).
pub fn new_wood_piece(
    wood: Material,
    cut: WoodCut,
    grams: u32,
    quality: Quality,
    id: Id,
    made_at: Option<MadeAt>,
) -> Item {
    let form = StockForm {
        stock: Stock::Plank,
        material: wood,
        source: None,
        weave: None,
        grams,
        wood: Some(cut),
        pattern: None,
        textile: None,
    };
    new_item(form, quality, id, made_at)
}

/// `grams` of wood cut into pieces of `blank`'s usual weight, the last one
/// lighter; a last piece under `LEAST_PIECE_GRAMS` is left out (offcuts).
pub fn piece_grams(blank: Blank, grams: u32) -> Vec<u32> {
    let usual = blank.usual_grams();
    let mut pieces = vec![usual; (grams / usual) as usize];
    let rest = grams % usual;
    if rest >= LEAST_PIECE_GRAMS {
        pieces.push(rest);
    }
    pieces
}

/// The pieces of kindling `grams` of offcuts make: one a whole kilogram.
pub fn kindling_pieces(grams: u32) -> u32 {
    grams / KINDLING_GRAMS
}

/// The kindling `grams` of offcuts of `wood` make, if a piece or more.
pub fn offcuts(
    wood: Material,
    grams: u32,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Option<Item> {
    let count = kindling_pieces(grams);
    (count > 0).then(|| new_kindling(wood, count, new_id(), made_at))
}

/// The wood an item is of, if it is a log or wood stock.
pub fn wood_of(item: &Item) -> Option<Material> {
    match (item.log(), item.wood_cut()) {
        (Some(log), _) => Some(log.wood),
        (None, Some(_)) => item.stock().map(|stock| stock.material),
        _ => None,
    }
}
