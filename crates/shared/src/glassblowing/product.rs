//! What glass makes (owner): bottles, cups, goblets, wine bottles, jugs and
//! flasks, and Alchemy's retort, alembic and pelican. Lantern panes, beads
//! and tiles come later.

use crate::craft::Draft;
use crate::item::ItemKind;
use crate::vessel::VesselKind;

/// One thing glass makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Product {
    pub kind: ItemKind,
    /// Which vessel, for `ItemKind::Vessel`; `None` for any glass one.
    pub vessel: Option<VesselKind>,
    /// Whether it is finished on the Pontil: a goblet's foot, a jug's
    /// handle, the apparatus' arms and spouts (Claude's first guesses).
    pub pontil: bool,
}

const fn product(kind: ItemKind, vessel: Option<VesselKind>, pontil: bool) -> Product {
    Product {
        kind,
        vessel,
        pontil,
    }
}

/// Everything glass makes.
pub const PRODUCTS: [Product; 10] = [
    product(ItemKind::Bottle, None, false),
    product(ItemKind::Vessel, None, false),
    product(ItemKind::Vessel, Some(VesselKind::Cup), false),
    product(ItemKind::Vessel, Some(VesselKind::Goblet), true),
    product(ItemKind::Vessel, Some(VesselKind::WineBottle), false),
    product(ItemKind::Vessel, Some(VesselKind::Jug), true),
    product(ItemKind::Vessel, Some(VesselKind::Flask), false),
    product(ItemKind::Retort, None, true),
    product(ItemKind::Alembic, None, true),
    product(ItemKind::Pelican, None, true),
];

/// The glass vessels.
pub const GLASS_VESSELS: [VesselKind; 5] = [
    VesselKind::Cup,
    VesselKind::Goblet,
    VesselKind::WineBottle,
    VesselKind::Jug,
    VesselKind::Flask,
];

impl Product {
    /// What a draft makes in glass, if glass makes it: a vessel by the one
    /// it asks for (any glass one, rolled, if none).
    pub fn of(draft: &Draft) -> Option<&'static Self> {
        let vessel = match draft.kind {
            ItemKind::Vessel => draft.request.vessel,
            _ => None,
        };
        PRODUCTS
            .iter()
            .find(|product| product.kind == draft.kind && product.vessel == vessel)
    }
}
