//! `Stock`: which in-between material a piece is, and what that one is like:
//! its materials, the size a piece usually comes in, the largest one, and the
//! cells a piece takes by its grams.

use serde::{Deserialize, Serialize};

use crate::item::{ItemKind, Shape};
use crate::material::{Category, Material, WOODS};

/// One of the in-between materials, each its own `ItemKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stock {
    /// A cast bar of one metal.
    Ingot,
    /// A tanned skin: leather, suede, rawhide, buff leather, fur or parchment.
    Leather,
    /// A bolt of woven (or felted) cloth.
    Cloth,
    /// A skein of spun thread.
    Thread,
    /// A sawn plank of one wood.
    Plank,
    /// Raw fibre, cleaned but not yet carded or spun (tailoring plan PR 1):
    /// which fibre is `StockForm::source` (`shared::fibre`).
    Fibre,
    /// A gem cutter's abrasive (jewellery plan PR 1): emery or diamond dust,
    /// fed to a Lapidary Wheel's Lap.
    Abrasive,
    /// A cake of glass (glass and pottery plan PR 1): its colour by key in
    /// `StockForm::source` (`glass::GlassColour`); cullet is any glass.
    Glass,
    /// A lump of clay of the body it fires into (glass and pottery plan PR 1:
    /// Earthenware, Stoneware or Porcelain, `clay::BODIES`).
    Clay,
    /// A dragon's sound scales, taken whole from its body (dragons plan PR 1), for
    /// scale armour in Smithing.
    DragonScales,
}

/// The tannages leather comes in (owner): fur keeps its hair on; parchment
/// (leatherwork plan PR 3) is limed and scraped thin.
pub const TANNAGES: [Material; 6] = [
    Material::Leather,
    Material::Suede,
    Material::Rawhide,
    Material::BuffLeather,
    Material::Fur,
    Material::Parchment,
];

/// The abrasives gems are cut with (jewellery plan PR 1): emery cuts most
/// stones, diamond dust every one.
pub const ABRASIVES: [Material; 2] = [Material::Emery, Material::DiamondDust];

/// The fibres thread is spun from.
pub const FIBRES: [Material; 7] = [
    Material::Linen,
    Material::Hemp,
    Material::Ramie,
    Material::Cotton,
    Material::Wool,
    Material::Silk,
    Material::Haircloth,
];

impl Stock {
    pub const ALL: [Self; 10] = [
        Self::Ingot,
        Self::Leather,
        Self::Cloth,
        Self::Thread,
        Self::Plank,
        Self::Fibre,
        Self::Abrasive,
        Self::Glass,
        Self::Clay,
        Self::DragonScales,
    ];

    /// Its kind of item.
    pub const fn kind(self) -> ItemKind {
        match self {
            Self::Ingot => ItemKind::Ingot,
            Self::Leather => ItemKind::Leather,
            Self::Cloth => ItemKind::Cloth,
            Self::Thread => ItemKind::Thread,
            Self::Plank => ItemKind::Plank,
            Self::Fibre => ItemKind::Fibre,
            Self::Abrasive => ItemKind::Abrasive,
            Self::Glass => ItemKind::Glass,
            Self::Clay => ItemKind::Clay,
            Self::DragonScales => ItemKind::DragonScales,
        }
    }

    /// The stock a kind of item is, if any.
    pub fn of(kind: ItemKind) -> Option<Self> {
        Self::ALL.into_iter().find(|stock| stock.kind() == kind)
    }

    /// Every material a piece of it may be, in a fixed order.
    pub fn materials(self) -> Vec<Material> {
        match self {
            Self::Ingot => (Material::ALL.into_iter())
                .filter(|material| material.category() == Category::Metal)
                .collect(),
            Self::Leather => TANNAGES.to_vec(),
            // Felt is pressed, not woven, but sold by the bolt all the same.
            Self::Cloth => [FIBRES.as_slice(), &[Material::Felt]].concat(),
            // Fibre by the thread it is spun into.
            Self::Thread | Self::Fibre => FIBRES.to_vec(),
            Self::Plank => WOODS.iter().map(|wood| wood.material).collect(),
            Self::Abrasive => ABRASIVES.to_vec(),
            Self::Glass => vec![Material::Glass],
            Self::Clay => crate::clay::BODIES.to_vec(),
            Self::DragonScales => vec![Material::DragonScale],
        }
    }

    /// Whether a piece of it may be `material`.
    pub fn takes(self, material: Material) -> bool {
        self.materials().contains(&material)
    }

    /// What a piece usually weighs, as shops sell and Give Item gives it: a
    /// kilogram bar, a side of leather, a bolt, a skein, a plank, a bundle of
    /// fibre, a pouch of abrasive, a cake of glass, a lump of clay, a
    /// drake's scales.
    pub const fn usual_grams(self) -> u32 {
        match self {
            Self::Ingot => 1000,
            Self::Leather => 1500,
            Self::Cloth => 1000,
            Self::Thread => 100,
            Self::Plank => 3000,
            Self::Fibre => 500,
            Self::Abrasive => 100,
            Self::Glass => 1000,
            Self::Clay => 2000,
            Self::DragonScales => 2500,
        }
    }

    /// The most one piece may weigh: pieces join no further.
    pub const fn most_grams(self) -> u32 {
        match self {
            Self::Ingot | Self::Leather | Self::Cloth | Self::Fibre | Self::Glass => 10_000,
            Self::Thread | Self::Abrasive => 1000,
            Self::Clay | Self::DragonScales | Self::Plank => 20_000,
        }
    }

    /// The cells a piece of `grams` takes: larger pieces more, planks long.
    pub fn shape(self, grams: u32) -> Shape {
        let (width, height) = match self {
            Self::Ingot | Self::Glass => match grams {
                ..=2000 => (1, 1),
                2001..=5000 => (2, 1),
                _ => (2, 2),
            },
            Self::Leather | Self::Cloth | Self::DragonScales => match grams {
                ..=1000 => (1, 1),
                1001..=3000 => (2, 1),
                3001..=6000 => (2, 2),
                _ => (3, 2),
            },
            // Heavy and dense: a lump grows slowly.
            Self::Clay => match grams {
                ..=2000 => (2, 1),
                2001..=8000 => (2, 2),
                _ => (3, 2),
            },
            // Loose and bulky: more cells than cloth of its weight.
            Self::Fibre => match grams {
                ..=500 => (1, 1),
                501..=1500 => (2, 1),
                1501..=4000 => (2, 2),
                _ => (3, 2),
            },
            Self::Thread | Self::Abrasive => match grams {
                ..=250 => (1, 1),
                _ => (2, 1),
            },
            // A log is 8 cells for its metre: a whole plank is as long.
            Self::Plank => match grams {
                ..=1000 => (2, 1),
                1001..=2500 => (4, 1),
                2501..=6000 => (8, 1),
                _ => (8, 2),
            },
        };
        Shape::rectangle(width, height)
    }
}
