//! The shield's row of the table of kinds (`def.rs`, shields plan PR 1): held
//! in one hand. Its form says its name, cells and weight (`shared::shield`):
//! these are only for one without.

use super::item_def::{HELD, plain};
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn shield_def(self) -> ItemDef {
        plain("Shield", 4000, Shape::rectangle(3, 3)).worn(HELD)
    }
}
