//! What Leatherwork makes from a draft (leatherwork plan PR 4, owner
//! 2026-12-01: whatever is mainly leather): the tools its row must have,
//! what its Awl step takes (thread or sinew, buckles, rivets), whether the
//! Last may harden it in hot water, and what suits it. Claude's first
//! guesses, to tune by playing.

use super::Tool;
use crate::armour::Construction;
use crate::item::ItemKind;

/// One thing Leatherwork makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Product {
    pub kind: ItemKind,
    /// The tools its row must have, in any order; more add steps.
    pub tools: &'static [Tool],
    /// Armour's construction (a draft asking another isn't this product):
    /// Leather, or a brigandine's plates in cloth.
    pub construction: Option<Construction>,
    /// Sewn: the Awl's step takes thread or sinew.
    pub sewn: bool,
    /// Buckles it must have (`part`'s, any metal).
    pub buckles: u32,
    /// Riveted (a brigandine): the Awl's step takes rivets by its weight.
    pub riveted: bool,
    /// The Last may harden it in hot water: its leather comes out
    /// Hardened Leather (cuir bouilli).
    pub moulded: bool,
    /// How many one process makes (straps and cords by the handful).
    pub batch: u32,
}

const fn product(kind: ItemKind, tools: &'static [Tool]) -> Product {
    Product {
        kind,
        tools,
        construction: None,
        sewn: true,
        buckles: 0,
        riveted: false,
        moulded: false,
        batch: 1,
    }
}

const fn cut(kind: ItemKind, batch: u32) -> Product {
    Product {
        sewn: false,
        batch,
        ..product(kind, &[RoundKnife])
    }
}

const fn buckled(product: Product, buckles: u32) -> Product {
    Product { buckles, ..product }
}

const fn moulded(product: Product) -> Product {
    Product {
        moulded: true,
        ..product
    }
}

const fn armour(kind: ItemKind) -> Product {
    Product {
        construction: Some(Construction::Leather),
        ..moulded(product(kind, &[RoundKnife, Awl, Last]))
    }
}

use ItemKind as K;
use Tool::{Awl, Last, RoundKnife};

/// Every product, in the order the panel lists them.
pub const PRODUCTS: [Product; 40] = [
    // Footwear of the leather builds, shaped on the Last.
    product(K::Shoes, &[RoundKnife, Awl, Last]),
    product(K::Boots, &[RoundKnife, Awl, Last]),
    product(K::Sandals, &[RoundKnife, Awl, Last]),
    product(K::Slippers, &[RoundKnife, Awl, Last]),
    // Belts with a buckle; bags.
    buckled(product(K::Belt, &[RoundKnife, Awl]), 1),
    product(K::Pouch, &[RoundKnife, Awl]),
    product(K::HerbPouch, &[RoundKnife, Awl]),
    buckled(product(K::Backpack, &[RoundKnife, Awl]), 2),
    // Leather clothing (owner: every clothing form of leather; fur linings,
    // felt and padding are Tailoring's).
    product(K::Gloves, &[RoundKnife, Awl]),
    product(K::FingerlessGloves, &[RoundKnife, Awl]),
    product(K::Vest, &[RoundKnife, Awl]),
    product(K::Doublet, &[RoundKnife, Awl]),
    product(K::Trousers, &[RoundKnife, Awl]),
    product(K::Skirt, &[RoundKnife, Awl]),
    product(K::Cap, &[RoundKnife, Awl]),
    product(K::Hat, &[RoundKnife, Awl, Last]),
    // Armour of construction Leather, hardened in hot water on the Last.
    armour(K::TorsoArmour),
    armour(K::ArmArmour),
    armour(K::LegArmour),
    armour(K::ShoulderArmour),
    armour(K::WaistArmour),
    armour(K::FootArmour),
    armour(K::Helmet),
    armour(K::Gorget),
    // Brigandines (owner: mainly leather, taking rivets): plates of
    // hardened leather riveted inside a leather cover. Metal plates would
    // be a smith's part, which doesn't exist yet.
    Product {
        construction: Some(Construction::PlatesInCloth),
        riveted: true,
        ..armour(K::TorsoArmour)
    },
    // Holders for ammunition.
    product(K::Quiver, &[RoundKnife, Awl]),
    product(K::BoltCase, &[RoundKnife, Awl]),
    product(K::ShotPouch, &[RoundKnife, Awl]),
    // Slings and lassos: cut and plaited.
    product(K::Sling, &[RoundKnife, Awl]),
    cut(K::Lasso, 1),
    // A waterskin, sewn and sealed.
    product(K::Vessel, &[RoundKnife, Awl]),
    // Weapons' holders (leatherwork plan PR 1), moulded to the blade.
    moulded(product(K::Sheath, &[RoundKnife, Awl, Last])),
    moulded(product(K::Scabbard, &[RoundKnife, Awl, Last])),
    buckled(product(K::Frog, &[RoundKnife, Awl]), 1),
    // Pets' tack (companions' home plan PR 9, `shared::tack`): a collar and
    // a pack belt buckled, a saddle shaped on the Last with saddlebags.
    buckled(product(K::PetCollar, &[RoundKnife, Awl]), 1),
    buckled(product(K::PackBelt, &[RoundKnife, Awl]), 2),
    buckled(moulded(product(K::Saddle, &[RoundKnife, Awl, Last])), 2),
    // Parts: straps for Smithing's plate, cords and thongs for necklaces.
    cut(K::Strap, 4),
    // Traps (traps plan PR 10): a snare's noose and a tripwire cut from a
    // cord (`trap::TrapPiece::made_by`).
    cut(K::Trap, 1),
    cut(K::TrapTrigger, 1),
];

/// Leather cords and thongs, cut by the dozen (owner: for Jewellery's
/// necklaces, sold by leatherworkers too).
pub const CORDS: Product = cut(K::LeatherCord, 12);

impl Product {
    /// What Leatherwork makes of `kind` asking `construction` (armour's;
    /// none asked is leather), if anything.
    pub fn of(kind: ItemKind, construction: Option<Construction>) -> Option<&'static Product> {
        if kind == K::LeatherCord {
            return Some(&CORDS);
        }
        let asked = construction.unwrap_or(Construction::Leather);
        PRODUCTS.iter().find(|product| {
            product.kind == kind && product.construction.is_none_or(|made| made == asked)
        })
    }

    /// Every product, cords included.
    pub fn all() -> impl Iterator<Item = &'static Product> {
        PRODUCTS.iter().chain(std::iter::once(&CORDS))
    }
}
