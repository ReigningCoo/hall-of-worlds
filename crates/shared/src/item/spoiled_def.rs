//! The spoiled kind's row of the table of kinds (`def.rs`; durability plan
//! PR 2): what a decayed stack becomes (`durability::spoil`), its name,
//! weight and cells in its form. No quality, never stacking with others.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn spoiled_def(self) -> ItemDef {
        plain("Spoiled", 100, Shape::rectangle(1, 1)).without_quality()
    }
}
