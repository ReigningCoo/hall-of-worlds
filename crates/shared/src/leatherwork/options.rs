//! Which of Leatherwork's tools decides which option of what it makes
//! (`craft::OptionTable`; owner: options belong to tool steps), and the
//! request a finished product is rolled from. The Round Knife cuts the
//! pattern (an armour's style, which vessel, footwear's height and toe);
//! the Awl sews the build (an armour's construction, footwear's build and
//! fastening); the Last shapes footwear's heel and the fit (the draft's
//! size, always kept) and hardens in hot water (the leather,
//! `Making::hardened`); the Stamps decorate, dye and finish. A product's leather is always its
//! stock's (`craft::finish`).

use super::{Product, Tool};
use crate::craft::{Decides, Draft, OptionTable};
use crate::item::ItemKind;
use crate::item_form::{Field, RollRequest, fields};
use crate::trap::{TrapCraft, craft_makes, craft_piece};
use crate::vessel::VesselKind;

/// Every row: the first covering a kind and an option counts.
pub const OPTIONS: OptionTable = OptionTable(&[
    Decides {
        tool: ItemKind::RoundKnife,
        field: Field::Style,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::RoundKnife,
        field: Field::Vessel,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::RoundKnife,
        field: Field::Height,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::RoundKnife,
        field: Field::Toe,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Awl,
        field: Field::Construction,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Awl,
        field: Field::Build,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Awl,
        field: Field::Fastening,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Last,
        field: Field::Heel,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Stamps,
        field: Field::Decoration,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Stamps,
        field: Field::Dye,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Stamps,
        field: Field::Finish,
        kinds: &[],
    },
]);

/// The kind of item a tool counts as in the crafting rules' tables.
pub fn tool_kind(tool: Tool) -> ItemKind {
    tool.item()
}

/// The vessel Leatherwork makes: a waterskin.
pub const LEATHER_VESSEL: VesselKind = VesselKind::Waterskin;

/// The request a product is finished from: the draft's, cut down to the
/// options the tools `used` decided, an armour's construction the
/// product's, and a vessel a waterskin.
pub fn request_for(draft: &Draft, product: &Product, used: &[Tool]) -> RollRequest {
    let used: Vec<ItemKind> = used.iter().map(|&tool| tool_kind(tool)).collect();
    let mut request = OPTIONS.kept(draft.kind, draft.request, &used);
    let takes = fields(draft.kind);
    if takes.contains(&Field::Construction) {
        request.construction = product.construction;
    }
    if takes.contains(&Field::Vessel) {
        request.vessel = Some(LEATHER_VESSEL);
    }
    // A trap's piece is what it is, decided by no tool (traps plan PR 10).
    request.trap = craft_piece(draft.kind, draft.request.trap, TrapCraft::Leatherwork);
    request
}

/// Whether a draft asks for what Leatherwork can't make of its kind: a
/// vessel other than a waterskin, a trap another craft makes.
pub fn draft_allowed(draft: &Draft) -> bool {
    let vessel = (draft.request.vessel).is_none_or(|vessel| vessel == LEATHER_VESSEL);
    vessel && craft_makes(draft.kind, draft.request.trap, TrapCraft::Leatherwork)
}
