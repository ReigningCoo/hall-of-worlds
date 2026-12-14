//! Which smithing step decides which option of a draft (owner: options
//! belong to tools; smithing plan PR 2): the anvil's Forge a blade's or
//! head's shape (its limits) and a part's design and hoops' cask size (PR 5),
//! the vise's Fit armour's style and the dye of its cloth, lacing and straps
//! (PR 8) and whether it has sleeves, the files' Finish armour's finish; the
//! mail pliers' Weave mail mail's links, weave and rings, and on mail (which
//! has no Fit) the vise's options too; the swage block's Swage scales' shape
//! and scales' or lamellae's size (PR 9). A piece's metal is always its
//! ingot's, and armour's construction its blank's; the rest (which cloth,
//! lining) are rolled.

use super::Step;
use crate::craft::{Decides, Draft, OptionTable, WorkHistory};
use crate::item::ItemKind;
use crate::item_form::{Field, RollRequest};

/// Smithing's option table, by each step's first tool.
pub const OPTIONS: OptionTable = OptionTable(&[
    Decides {
        tool: ItemKind::Anvil,
        field: Field::Limits,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Anvil,
        field: Field::Part,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Anvil,
        field: Field::CaskSize,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Vise,
        field: Field::Style,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Vise,
        field: Field::Dye,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Vise,
        field: Field::Sleeves,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Files,
        field: Field::Finish,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::MailPliers,
        field: Field::Links,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::MailPliers,
        field: Field::Weave,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::MailPliers,
        field: Field::Rings,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::SwageBlock,
        field: Field::ScaleShape,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::SwageBlock,
        field: Field::PlateSize,
        kinds: &[],
    },
]);

impl Step {
    /// The tool that stands for it in the option table and a work piece's
    /// history: its first.
    pub fn tool(self) -> ItemKind {
        self.tools()[0]
    }
}

/// The tools `steps` stand for (`Step::tool`).
pub fn step_tools(steps: &[Step]) -> Vec<ItemKind> {
    steps.iter().map(|step| step.tool()).collect()
}

/// The tools used on a piece: those in its history (the first process's)
/// and `steps`'.
pub fn used_tools(history: &WorkHistory, steps: &[Step]) -> Vec<ItemKind> {
    let before = history.roots.iter().map(|&(tool, _)| tool);
    before.chain(step_tools(steps)).collect()
}

/// What `draft` is finished as once the tools `used` have worked it
/// (`used_tools`): only the options they decided, and armour's construction
/// always (its blank's). Mail is finished by the mail pliers with no Fit
/// step, so there they decide the vise's options too (style, dye, sleeves).
/// The metal is the work piece's (`craft::finish`).
pub fn request_for(draft: &Draft, used: &[ItemKind]) -> RollRequest {
    let mut used = used.to_vec();
    if used.contains(&ItemKind::MailPliers) {
        used.push(ItemKind::Vise);
    }
    let mut request = OPTIONS.kept(draft.kind, draft.request, &used);
    request.construction = draft.request.construction;
    // A trap's piece is what it is, decided by no tool (traps plan PR 10).
    request.trap = draft.request.trap;
    request
}
