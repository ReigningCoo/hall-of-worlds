//! What Tailoring makes from a design (tailoring plan PR 3, owner
//! 2026-12-01): clothes and underclothes of cloth or felt (leather ones
//! are Leatherwork's), surcoats, tabards and cloaks, and padding quilted
//! at the Needle (gambesons, arming caps and vests, padded gloves and
//! chausses). Every one is cut out with the Shears and sewn with the
//! Needle; a Vat may follow, dyeing it or bathing it in a potion.

use crate::armour::Construction;
use crate::item::ItemKind;

/// One thing Tailoring makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Product {
    pub kind: ItemKind,
    /// Armour's construction: Padded (a draft asking another isn't this
    /// product).
    pub construction: Option<Construction>,
    /// May be made of a narrow band from a Band Loom (belts, neckwear).
    pub narrow: bool,
    /// Quilted in layers at the Needle (`padding_layers`).
    pub padded: bool,
}

const fn garment(kind: ItemKind) -> Product {
    Product {
        kind,
        construction: None,
        narrow: false,
        padded: false,
    }
}

const fn narrow(kind: ItemKind) -> Product {
    Product {
        narrow: true,
        ..garment(kind)
    }
}

const fn padded(kind: ItemKind, construction: Option<Construction>) -> Product {
    Product {
        construction,
        padded: true,
        ..garment(kind)
    }
}

use Construction::Padded;
use ItemKind as K;

/// Every product but the clothes and underclothes (`Product::of` finds
/// those by their kinds' lists).
pub const OTHERS: [Product; 10] = [
    garment(K::Surcoat),
    garment(K::Tabard),
    garment(K::Cloak),
    padded(K::PaddedGloves, Some(Padded)),
    padded(K::PaddedChausses, Some(Padded)),
    padded(K::ArmingCap, Some(Padded)),
    padded(K::ArmingVest, Some(Padded)),
    padded(K::TorsoArmour, Some(Padded)),
    padded(K::ArmArmour, Some(Padded)),
    padded(K::LegArmour, Some(Padded)),
];

impl Product {
    /// What Tailoring makes of `kind` asking `construction` (armour's; none
    /// asked is Padded), if anything.
    pub fn of(kind: ItemKind, construction: Option<Construction>) -> Option<Product> {
        if ItemKind::ALL_CLOTHING.contains(&kind) || ItemKind::ALL_UNDER.contains(&kind) {
            return Some(match kind {
                K::Belt | K::Neckwear => narrow(kind),
                _ => garment(kind),
            });
        }
        let asked = construction.unwrap_or(Padded);
        OTHERS.into_iter().find(|product| {
            product.kind == kind && product.construction.is_none_or(|made| made == asked)
        })
    }

    /// Every product.
    pub fn all() -> impl Iterator<Item = Product> {
        let clothes = ItemKind::ALL_CLOTHING.into_iter();
        let under = ItemKind::ALL_UNDER.into_iter();
        (clothes.chain(under))
            .filter_map(|kind| Product::of(kind, None))
            .chain(OTHERS)
    }
}

/// Layers of a quilted piece by the Sewing sub-skill's root (owner: 18 to
/// 30).
pub fn padding_layers(sewing_root: u32) -> u32 {
    (18 + 3 * sewing_root).min(30)
}
