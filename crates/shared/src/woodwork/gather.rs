//! Big joined things are built of many pieces: each input box takes one
//! named, and more like it to hand (carried, or lying in reach) make up what
//! it holds too little of. So a cask of any size comes from riven staves of
//! the usual weight, and a table from sawn planks. Anything else is made from
//! the piece named alone, and takes more only when that is too small: a dozen
//! arrows from a few shafts, a giant's bow from more than one stave. Boxes of
//! the same wood are evened out, a piece shared between them if need be, so
//! that wood enough in all is enough for each.

use super::{Product, Workshop};
use crate::craft::MaterialUse;
use crate::furniture::FURNITURE_KINDS;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::item_form::ItemForm;

/// A box's share of a piece: all of it, or some grams, the rest another box's.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Share {
    piece: Item,
    grams: u32,
}

impl Share {
    fn all(piece: Item) -> Self {
        let grams = grams(&piece);
        Self { piece, grams }
    }
}

/// One input box's wood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gathered {
    /// The piece named.
    named: Share,
    /// More like it, the worst first, then what other boxes share with it.
    more: Vec<Share>,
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
            named: Share::all(piece),
            more: Vec::new(),
        }
    }

    /// Everything gathered as one piece: the named one, weighing as much as
    /// all of them.
    pub(super) fn whole(&self) -> Item {
        let mut whole = self.named.piece.clone();
        if let Some(ItemForm::Stock(form)) = &mut whole.form {
            form.grams = self.held();
        }
        whole
    }

    /// The grams in it.
    fn held(&self) -> u32 {
        (self.shares().map(|share| share.grams)).fold(0, u32::saturating_add)
    }

    /// Its pieces in the order they are used up: the one named last, so that
    /// it is there for the next run too.
    fn shares(&self) -> impl Iterator<Item = &Share> {
        self.more.iter().chain([&self.named])
    }

    /// How many grams to take of each piece, in order, for `wanted` in all;
    /// pieces not needed are left out.
    pub fn taking(&self, wanted: u32) -> Vec<(&Item, u32)> {
        let mut left = wanted;
        let mut taking = Vec::new();
        for share in self.shares() {
            let used = share.grams.min(left);
            if used > 0 {
                taking.push((&share.piece, used));
            }
            left -= used;
        }
        taking
    }

    /// Gives `other` up to `most` grams of the last of its pieces that may be
    /// used with `other`'s, the one named only if no other will do; how many
    /// it gave.
    fn give(&mut self, other: &mut Self, most: u32, today: u64) -> u32 {
        let suits =
            |share: &&mut Share| share.grams > 0 && alike(&other.named.piece, &share.piece, today);
        let from = (self.more.iter_mut().rev())
            .chain([&mut self.named])
            .find(suits);
        let Some(from) = from else {
            return 0;
        };
        let grams = from.grams.min(most);
        from.grams -= grams;
        if other.named.piece.id == from.piece.id {
            other.named.grams += grams;
            return grams;
        }
        let theirs = (other.more.iter()).position(|share| share.piece.id == from.piece.id);
        match theirs {
            Some(at) => other.more[at].grams += grams,
            None => {
                let piece = from.piece.clone();
                other.more.push(Share { piece, grams });
            }
        }
        grams
    }
}

/// Evens out what the boxes hold, as far as their woods allow.
fn even_out(boxes: &mut [Gathered], today: u64) {
    let all = boxes.len();
    let pairs = (0..all).flat_map(|from| (0..all).map(move |to| [from, to]));
    let pairs: Vec<[usize; 2]> = pairs.filter(|[from, to]| from != to).collect();
    // Each gift brings two boxes closer, so this ends.
    let mut moved = true;
    while moved {
        moved = false;
        for &pair in &pairs {
            let Ok([giving, other]) = boxes.get_disjoint_mut(pair) else {
                continue;
            };
            loop {
                let over = giving.held().saturating_sub(other.held()) / 2;
                if over == 0 || giving.give(other, over, today) == 0 {
                    break;
                }
                moved = true;
            }
        }
    }
}

/// How many grams to take of each piece in all when each of `boxes` gives
/// what `uses` asks of it, in order: a piece two of them share comes once.
pub fn taking_from<'a>(boxes: &'a [Gathered], uses: &[MaterialUse]) -> Vec<(&'a Item, u32)> {
    let mut all: Vec<(&Item, u32)> = Vec::new();
    for (gathered, used) in boxes.iter().zip(uses) {
        for (piece, grams) in gathered.taking(used.taken()) {
            match all.iter_mut().find(|(there, _)| there.id == piece.id) {
                Some((_, taken)) => *taken += grams,
                None => all.push((piece, grams)),
            }
        }
    }
    all
}

impl Inventory {
    /// `named` pieces, each with as much more like it as is to hand at
    /// `shop`, shared out so that the boxes hold the same as near as can be.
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
                boxes[at].more.push(Share::all(piece.clone()));
                used.push(piece.id);
            }
        }
        even_out(&mut boxes, shop.today);
        boxes
    }
}

#[cfg(test)]
mod tests;
