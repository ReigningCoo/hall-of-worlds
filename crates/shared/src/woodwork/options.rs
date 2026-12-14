//! Which of Woodwork's tools decides which option of what it makes
//! (`craft::OptionTable`), and the request a finished product is rolled from:
//! of the wood it was made from, and with a wooden head only (Blunt or Fire)
//! until Smithing makes metal ones (PR 9). A product's wood is always its
//! work piece's (`craft::finish`).

use super::{Product, Tool};
use crate::craft::{Decides, Draft, OptionTable};
use crate::item::ItemKind;
use crate::item_form::{Field, RollRequest};
use crate::ranged::{Ammo, AmmoMake, Head};
use crate::trap::{TrapCraft, craft_piece};

/// The Chisel shapes an arrow's or bolt's head; the Mallet sets a cask's
/// size as it is raised; furniture's design is carved or joined and its
/// size sawn.
pub const OPTIONS: OptionTable = OptionTable(&[
    Decides {
        tool: ItemKind::Chisel,
        field: Field::Ammo,
        kinds: &[ItemKind::Arrow, ItemKind::CrossbowBolt],
    },
    Decides {
        tool: ItemKind::Hammer,
        field: Field::CaskSize,
        kinds: &[ItemKind::Cask],
    },
    // Furniture (PR 6): the Mallet a standing barrel's or crates' design, the
    // Chisel any other piece's; the Saw its size.
    Decides {
        tool: ItemKind::Hammer,
        field: Field::Furniture,
        kinds: &[ItemKind::StandingBarrel, ItemKind::Crates],
    },
    Decides {
        tool: ItemKind::Chisel,
        field: Field::Furniture,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Saw,
        field: Field::FurnitureSize,
        kinds: &[],
    },
]);

/// The heads Woodwork makes, wholly of wood: a turned knob and a bound wad.
pub const WOODEN_HEADS: [Head; 2] = [Head::Blunt, Head::Fire];

/// The kind of item a tool counts as in the crafting rules' tables
/// (`craft::OptionTable`, `craft::WorkHistory`): its item's, none for the
/// Workbench's own Lathe.
pub fn tool_kind(tool: Tool) -> Option<ItemKind> {
    tool.item()
}

/// Whether a draft's head, if it asks for one, is one Woodwork makes, of the
/// ammunition its kind is.
pub fn head_allowed(draft: &Draft) -> bool {
    match draft.request.ammo {
        None => true,
        Some(make) => {
            Ammo::of_kind(draft.kind)
                .iter()
                .any(|&(ammo, _)| ammo == make.ammo)
                && !make.damaged
                && make.head.is_none_or(|head| WOODEN_HEADS.contains(&head))
        }
    }
}

/// The request a product is finished from: the draft's, cut down to the
/// options the tools `used` decided, its ammunition (when not kept) a whole
/// one with a Blunt head (a wooden one, when it has a head).
pub fn request_for(draft: &Draft, product: &Product, used: &[Tool]) -> RollRequest {
    let used: Vec<ItemKind> = used.iter().filter_map(|&tool| tool_kind(tool)).collect();
    let mut request = OPTIONS.kept(draft.kind, draft.request, &used);
    // A trap's piece is what it is, decided by no tool (traps plan PR 10).
    request.trap = craft_piece(draft.kind, draft.request.trap, TrapCraft::Woodwork);
    if request.ammo.is_none()
        && let Some(&(ammo, _)) = Ammo::of_kind(product.kind).first()
    {
        let head = ammo.has_head().then_some(Head::Blunt);
        request.ammo = Some(AmmoMake {
            ammo,
            head,
            damaged: false,
        });
    }
    request
}
