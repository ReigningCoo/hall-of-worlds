//! The spoiled kind's row of the table of kinds (`def.rs`; durability plan
//! PR 2): what a decayed stack becomes (`durability::spoil`), its name,
//! weight and cells in its form. No quality, never stacking with others.
//! Also the pet's (companions plan PR 7), as alike.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn spoiled_def(self) -> ItemDef {
        if let Self::Pet = self {
            return self.pet_def();
        }
        plain("Spoiled", 100, Shape::rectangle(1, 1)).without_quality()
    }

    /// A pet for sale (`shared::pet`): its name and cells in its form, no
    /// quality, never stacking.
    pub(super) const fn pet_def(self) -> ItemDef {
        plain("Pet", crate::pet::PET_GRAMS, Shape::rectangle(2, 2)).without_quality()
    }
}
