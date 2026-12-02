//! Stock's rows of the table of kinds (`def.rs`): ingots, leather, cloth,
//! thread and planks (`shared::stock`), whose forms say their material, name,
//! cells and weight. Each piece its own item, with quality. Little labour:
//! their worth is mostly their material (`shared::value`).

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is a kind of stock (`shared::stock::Stock::kind`).
    pub const fn is_stock(self) -> bool {
        matches!(
            self,
            Self::Ingot | Self::Leather | Self::Cloth | Self::Thread | Self::Plank
        )
    }

    pub(super) const fn stock_def(self) -> ItemDef {
        let square = Shape::rectangle(1, 1);
        match self {
            Self::Ingot => plain("Ingot", 1000, square).taking(5),
            Self::Leather => plain("Leather", 1500, Shape::rectangle(2, 1)).taking(10),
            Self::Cloth => plain("Cloth", 1000, square).taking(10),
            Self::Thread => plain("Thread", 100, square).taking(5),
            _ => plain("Plank", 3000, Shape::rectangle(8, 1)).taking(5),
        }
    }
}
