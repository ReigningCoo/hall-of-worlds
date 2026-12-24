//! Big joined things are built of many pieces: each input box takes one
//! named, and more like it to hand (carried, or lying in reach) make up what
//! it holds too little of. So a cask of any size comes from riven staves of
//! the usual weight, and a table from sawn planks. Anything else is made from
//! the piece named alone, and takes more only when that is too small: a dozen
//! arrows from a few shafts, a giant's bow from more than one stave.

use super::{Product, Workshop};
use crate::furniture::FURNITURE_KINDS;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::item_form::ItemForm;

/// One input box's wood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gathered {
    /// The piece named.
    named: Item,
    /// More like it, the worst first.
    more: Vec<Item>,
}

impl Product {
    /// Whether each of its boxes is always made up from several pieces: casks,
    /// furniture and the like, built of staves or planks. Anything else uses
    /// the piece named by itself if that is big enough.
    pub fn built_of_pieces(&self) -> bool {
        matches!(
            self.kind,
            ItemKind::Cask | ItemKind::OilPress | ItemKind::SmallBox | ItemKind::BoltCase
        ) || FURNITURE_KINDS.contains(&self.kind)
    }
}

fn grams(piece: &Item) -> u32 {
    piece.stock().map_or(0, |stock| stock.grams)
}

/// Whether `other` may be used up with `named`: the same wood and cut, no
/// worse, and seasoned if `named` is.
fn alike(named: &Item, other: &Item, today: u64) -> bool {
    let cut = |piece: &Item| {
        let blank = piece.wood_cut()?.blank;
        Some((blank, piece.stock()?.material))
    };
    let quality = |piece: &Item| piece.material_quality().unwrap_or(Quality::Common);
    cut(named).is_some()
        && cut(named) == cut(other)
        && quality(other) >= quality(named)
        && (named.is_green_wood(today) || !other.is_green_wood(today))
}

impl Gathered {
    /// `piece` alone.
    pub(super) fn one(piece: Item) -> Self {
        Self {
            named: piece,
            more: Vec::new(),
        }
    }

    /// Everything gathered as one piece: the named one, weighing as much as
    /// all of them.
    pub(super) fn whole(&self) -> Item {
        let mut whole = self.named.clone();
        let all = self.pieces().map(grams).fold(0, u32::saturating_add);
        if let Some(ItemForm::Stock(form)) = &mut whole.form {
            form.grams = all;
        }
        whole
    }

    /// Its pieces in the order they are used up: the one named last, so that
    /// it is there for the next run too.
    fn pieces(&self) -> impl Iterator<Item = &Item> {
        self.more.iter().chain([&self.named])
    }

    /// How many grams to take of each piece, in order, for `wanted` in all;
    /// pieces not needed are left out.
    pub fn taking(&self, wanted: u32) -> Vec<(&Item, u32)> {
        let mut left = wanted;
        let mut taking = Vec::new();
        for piece in self.pieces() {
            let used = grams(piece).min(left);
            if used > 0 {
                taking.push((piece, used));
            }
            left -= used;
        }
        taking
    }
}

impl Inventory {
    /// `named` pieces, each with as much more like it as is to hand at
    /// `shop`, shared out so that the boxes hold about the same.
    pub(super) fn gather_wood(&self, named: &[Item], shop: &Workshop) -> Vec<Gathered> {
        let mut used: Vec<Id> = named.iter().map(|piece| piece.id).collect();
        let mut boxes: Vec<Gathered> = named.iter().cloned().map(Gathered::one).collect();
        let mut held: Vec<u32> = named.iter().map(grams).collect();
        let carried = self.stacks_where(|top| top.wood_cut().is_some());
        let carried = carried.map(|(stack, _)| stack);
        let mut pieces: Vec<&Item> = carried.chain(shop.lying).collect();
        pieces.sort_by_key(|piece| piece.material_quality());
        for piece in pieces {
            let least = (0..boxes.len())
                .filter(|&at| !used.contains(&piece.id) && alike(&named[at], piece, shop.today))
                .min_by_key(|&at| held[at]);
            if let Some(at) = least {
                held[at] = held[at].saturating_add(grams(piece));
                boxes[at].more.push(piece.clone());
                used.push(piece.id);
            }
        }
        boxes
    }
}

#[cfg(test)]
mod tests;
