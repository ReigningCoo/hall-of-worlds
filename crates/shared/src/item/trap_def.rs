//! Traps' rows of the table of kinds (`def.rs`, traps plan PR 1): a device
//! and a trigger of its own, each item's form (`trap::TrapForm`) saying which
//! with its name, cells and weight. These are only for one without a form.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn trap_def(self) -> ItemDef {
        match self {
            Self::TrapTrigger => plain("Trap Trigger", 100, Shape::rectangle(1, 1)),
            _ => plain("Trap", 1_000, Shape::rectangle(1, 1)),
        }
    }
}
