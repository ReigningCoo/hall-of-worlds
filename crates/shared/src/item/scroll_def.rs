//! Scrolls' rows of the table of kinds (`def.rs`): recipe scrolls
//! (`shared::recipe`) and spell scrolls (`shared::spell_scroll`), each one
//! cell, counted, no quality.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn scroll_def(self) -> ItemDef {
        let (name, grams) = match self {
            Self::SpellScroll => ("Spell Scroll", crate::spell_scroll::SCROLL_GRAMS),
            _ => ("Recipe", crate::recipe::RECIPE_GRAMS),
        };
        plain(name, grams, Shape::rectangle(1, 1))
            .without_quality()
            .counted()
    }
}
