//! What fired clay makes (owner): cups, jugs, tankards, flasks and bowls,
//! the Mortar and Pestle, and the Cupel and the smith's Crucible, both of
//! refractory clay. Tiles come later.

use crate::craft::Draft;
use crate::item::ItemKind;
use crate::vessel::VesselKind;

/// One thing fired clay makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Product {
    pub kind: ItemKind,
    /// Which vessel, for `ItemKind::Vessel`; `None` for any clay one.
    pub vessel: Option<VesselKind>,
    /// Whether it needs the Turning Tool: a jug's or tankard's handle
    /// pulled, a bowl's foot trimmed (Claude's first guesses).
    pub turned: bool,
    /// Whether it is refractory, for a forge's heat: tempered with Grog
    /// only, never glazed (the Cupel and the smith's Crucible).
    pub refractory: bool,
}

const fn product(kind: ItemKind, vessel: Option<VesselKind>, turned: bool) -> Product {
    Product {
        kind,
        vessel,
        turned,
        refractory: false,
    }
}

const fn refractory(kind: ItemKind) -> Product {
    Product {
        kind,
        vessel: None,
        turned: false,
        refractory: true,
    }
}

/// Everything fired clay makes.
pub const PRODUCTS: [Product; 9] = [
    product(ItemKind::Vessel, None, false),
    product(ItemKind::Vessel, Some(VesselKind::Cup), false),
    product(ItemKind::Vessel, Some(VesselKind::Jug), true),
    product(ItemKind::Vessel, Some(VesselKind::Tankard), true),
    product(ItemKind::Vessel, Some(VesselKind::Flask), false),
    product(ItemKind::Bowl, None, true),
    product(ItemKind::MortarAndPestle, None, false),
    refractory(ItemKind::Cupel),
    refractory(ItemKind::SmithsCrucible),
];

/// The clay vessels.
pub const CLAY_VESSELS: [VesselKind; 4] = [
    VesselKind::Cup,
    VesselKind::Jug,
    VesselKind::Tankard,
    VesselKind::Flask,
];

impl Product {
    /// What a draft makes in fired clay, if clay makes it: a vessel by the
    /// one it asks for (any clay one, rolled, if none).
    pub fn of(draft: &Draft) -> Option<&'static Self> {
        let vessel = match draft.kind {
            ItemKind::Vessel => draft.request.vessel,
            _ => None,
        };
        PRODUCTS
            .iter()
            .find(|product| product.kind == draft.kind && product.vessel == vessel)
    }

    /// Whether it is a vessel, porous unglazed (`UNGLAZED_STEPS`).
    pub fn holds_liquid(&self) -> bool {
        self.kind == ItemKind::Vessel
    }
}
