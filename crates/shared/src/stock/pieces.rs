//! Pieces of stock: making one, or as many as its grams need, joining two,
//! and taking grams off one.

use super::StockForm;
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::ItemForm;

/// A new piece of stock with id `id`: never magical, blessed or cursed.
pub fn new_item(form: StockForm, quality: Quality, id: Id, made_at: Option<MadeAt>) -> Item {
    let mut item = Item::new(id, form.stock.kind());
    item.quality = Some(quality);
    item.made_at = made_at;
    item.form = Some(ItemForm::Stock(form));
    item
}

/// New stock of `form`, in pieces of at most `Stock::most_grams`, all but the
/// last as heavy as they may be; none of 0 g. Each piece's id from `new_id`.
pub fn new_pieces(
    form: &StockForm,
    quality: Quality,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Vec<Item> {
    let most = form.stock.most_grams();
    let mut left = form.grams;
    let mut pieces = Vec::new();
    while left > 0 {
        let grams = left.min(most);
        left -= grams;
        let form = StockForm {
            grams,
            ..form.clone()
        };
        pieces.push(new_item(form, quality, new_id(), made_at));
    }
    pieces
}

/// Whether `adding` could join `piece`, one piece of stock becoming one: both
/// alone, alike in everything but their grams (`Item::looks_like`), together
/// no more than a piece may weigh, and taking no more cells than `piece`
/// does, so the joined piece still fits where it lies.
pub fn joins(piece: &Item, adding: &Item) -> bool {
    let (Some(form), Some(other)) = (piece.stock(), adding.stock()) else {
        return false;
    };
    let grams = form.grams.saturating_add(other.grams);
    piece.id != adding.id
        && piece.above.is_empty()
        && adding.above.is_empty()
        && piece.looks_like(adding)
        && grams <= form.stock.most_grams()
        && form.stock.shape(grams) == form.shape()
}

/// Takes `grams` off a piece of stock as a new piece with id `id`, leaving the
/// rest: `None` if it isn't stock or holds no more than `grams` (take the
/// whole piece instead), or for none.
pub fn take_grams(piece: &mut Item, grams: u32, id: Id) -> Option<Item> {
    let Some(ItemForm::Stock(form)) = &mut piece.form else {
        return None;
    };
    if grams == 0 || grams >= form.grams {
        return None;
    }
    form.grams -= grams;
    let mut taken = piece.clone();
    taken.id = id;
    taken.above.clear();
    if let Some(ItemForm::Stock(form)) = &mut taken.form {
        form.grams = grams;
    }
    Some(taken)
}

impl Item {
    /// Adds a piece of stock's grams to this one, which `joins` has allowed.
    pub(crate) fn join_stock(&mut self, part: &Item) {
        let grams = part.stock().map_or(0, |form| form.grams);
        if let Some(ItemForm::Stock(form)) = &mut self.form {
            // At the average condition by grams (durability plan).
            let joined = (self.condition).joined_by_grams(form.grams, part.condition, grams);
            self.condition = joined;
            form.grams += grams;
        }
    }
}
