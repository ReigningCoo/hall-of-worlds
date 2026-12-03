//! Metal-fitted woodwork (woodwork plan PR 10): what Woodwork makes with
//! Smithing's parts (`shared::part`), joined by the Mallet's Joinery. Arrows
//! and bolts with metal heads, casks with metal hoops, crossbows with a
//! metal prod (and perhaps a lock), axes, spears, polearms, maces and hammers
//! hafted from their heads (perhaps with a ferrule, butt spike or langets),
//! shields with a boss and rim, boxes and chests with hinges and corner
//! plates. The metal parts go in boxes of their own after the wood, carried.
//! Claude's first guesses, to tune by playing.

use super::product::{bent, dozen, product, seasoned};
use super::{Blank, Product, Tool};
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;
use crate::part::{Fitting, HeadOf, PartForm};

/// One metal part a product takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Arrowheads,
    BoltHeads,
    Hoops,
    /// A metal crossbow prod, the crossbow kept whole on it.
    Prod,
    /// A weapon's head, the weapon kept whole on it.
    Head,
    Fitting(Fitting),
}

impl Fit {
    /// The fit a part item is, if a part.
    pub fn of(item: &Item) -> Option<Self> {
        Some(match part_form(item)? {
            PartForm::Arrowheads { .. } => Self::Arrowheads,
            PartForm::BoltHeads { .. } => Self::BoltHeads,
            PartForm::CaskHoops { .. } => Self::Hoops,
            PartForm::Prod(_) => Self::Prod,
            PartForm::Head(_) => Self::Head,
            PartForm::Fittings { fitting, .. } => Self::Fitting(*fitting),
            PartForm::Buckle { .. } | PartForm::Rivets { .. } => return None,
        })
    }

    /// Whether it adds a quality step (`plan::FITTED_STEPS`): a lock,
    /// hinges or corner plates, which change nothing else.
    pub fn betters(self) -> bool {
        matches!(
            self,
            Self::Fitting(Fitting::CrossbowLock | Fitting::Hinges | Fitting::CornerPlates)
        )
    }
}

/// A part item's form.
pub fn part_form(item: &Item) -> Option<&PartForm> {
    match &item.form {
        Some(ItemForm::Part(part)) => Some(part),
        _ => None,
    }
}

use Blank::{Board, Shaft, Stave};
use ItemKind as K;
use Tool::{Chisel, Drawknife, Mallet, Saw};

const HAFT_FITTINGS: [Fit; 3] = [
    Fit::Fitting(Fitting::Ferrule),
    Fit::Fitting(Fitting::ButtSpike),
    Fit::Fitting(Fitting::Langets),
];
const BOX_FITTINGS: [Fit; 2] = [
    Fit::Fitting(Fitting::Hinges),
    Fit::Fitting(Fitting::CornerPlates),
];

const fn fitted(product: Product, metal: &'static [Fit], extras: &'static [Fit]) -> Product {
    Product {
        metal,
        extras,
        ..product
    }
}

/// Every metal-fitted product. A hafted weapon's is `HAFTED`, for any kind
/// a weapon head becomes.
pub const FITTED: [Product; 8] = [
    // Heads fitted to shafts by Joinery, by the dozen.
    dozen(fitted(
        product(K::Arrow, &[Shaft], &[Drawknife, Mallet]),
        &[Fit::Arrowheads],
        &[],
    )),
    dozen(fitted(
        product(K::CrossbowBolt, &[Shaft], &[Drawknife, Mallet]),
        &[Fit::BoltHeads],
        &[],
    )),
    // Staves bent at a fire and hooped; the hoops' size is the cask's.
    bent(fitted(
        product(K::Cask, &[Stave, Stave], &[Drawknife, Mallet]),
        &[Fit::Hoops],
        &[],
    )),
    // A stock sawn and carved for the prod, perhaps with a lock.
    seasoned(fitted(
        product(K::Crossbow, &[Board], &[Saw, Chisel, Mallet]),
        &[Fit::Prod],
        &[Fit::Fitting(Fitting::CrossbowLock)],
    )),
    HAFTED,
    // A boss over the grip and a rim bent to the outline.
    seasoned(fitted(
        product(K::Shield, &[Board, Board], &[Saw, Chisel, Mallet]),
        &[],
        &[
            Fit::Fitting(Fitting::ShieldBoss),
            Fit::Fitting(Fitting::ShieldRim),
        ],
    )),
    seasoned(fitted(
        product(K::SmallBox, &[Board], &[Saw, Chisel, Mallet]),
        &[],
        &BOX_FITTINGS,
    )),
    seasoned(fitted(
        product(K::Chest, &[Board, Board], &[Saw, Chisel, Mallet]),
        &[],
        &BOX_FITTINGS,
    )),
];

/// A weapon hafted from its head: a riven stave shaved and joined. Its kind
/// stands for every kind a head becomes (`HeadOf`).
pub const HAFTED: Product = seasoned(fitted(
    product(K::WeaponHead, &[Stave], &[Drawknife, Mallet]),
    &[Fit::Head],
    &HAFT_FITTINGS,
));

impl Product {
    /// What a draft of `kind` makes: wholly of wood with no metal parts,
    /// else its metal-fitted product.
    pub fn for_making(kind: ItemKind, metal: bool) -> Option<&'static Product> {
        if !metal {
            return Self::of(kind);
        }
        if HeadOf::of(kind).is_some() {
            return Some(&HAFTED);
        }
        FITTED.iter().find(|product| product.kind == kind)
    }

    /// Whether it is made from a head or prod carrying the whole weapon.
    pub fn from_fitted(&self) -> bool {
        self.metal
            .iter()
            .any(|fit| matches!(fit, Fit::Head | Fit::Prod))
    }

    /// How many of a metal part one run takes: a head a piece of
    /// ammunition, one of anything else.
    pub fn uses_of(&self, fit: Fit) -> u32 {
        match fit {
            Fit::Arrowheads | Fit::BoltHeads => self.batch,
            _ => 1,
        }
    }
}
