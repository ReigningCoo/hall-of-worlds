//! Which smithing step decides which option of a draft (owner: options
//! belong to tools; smithing plan PR 2): the anvil's Forge a blade's or
//! head's shape (its limits) and a part's design and hoops' cask size (PR 5),
//! the vise's Fit armour's style and the dye of its cloth, lacing and straps
//! (PR 8), the files' Finish armour's finish. A piece's metal is always its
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
        tool: ItemKind::Files,
        field: Field::Finish,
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
/// always (its blank's). The metal is the work piece's (`craft::finish`).
pub fn request_for(draft: &Draft, used: &[ItemKind]) -> RollRequest {
    let mut request = OPTIONS.kept(draft.kind, draft.request, used);
    request.construction = draft.request.construction;
    request
}
