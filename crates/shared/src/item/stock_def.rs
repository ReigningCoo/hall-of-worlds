//! Stock's rows of the table of kinds (`def.rs`): ingots, leather, cloth,
//! thread, planks, raw fibre, abrasives, glass, clay and dragon scales (`shared::stock`), whose forms say their material, name,
//! cells and weight. Each piece its own item, with quality. Little labour:
//! their worth is mostly their material (`shared::value`). Also work pieces
//! (`shared::craft`), half made.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is a kind of stock (`shared::stock::Stock::kind`).
    pub const fn is_stock(self) -> bool {
        matches!(
            self,
            Self::Ingot
                | Self::Leather
                | Self::Cloth
                | Self::Thread
                | Self::Plank
                | Self::Fibre
                | Self::Abrasive
                | Self::Glass
                | Self::Clay
                | Self::DragonScales
        )
    }

    /// Whether it is stock or a work piece, both in this file.
    pub(super) const fn is_stock_or_work(self) -> bool {
        self.is_stock() || matches!(self, Self::WorkPiece)
    }

    pub(super) const fn stock_def(self) -> ItemDef {
        let square = Shape::rectangle(1, 1);
        match self {
            Self::Ingot => plain("Ingot", 1000, square).taking(5),
            Self::Leather => plain("Leather", 1500, Shape::rectangle(2, 1)).taking(10),
            Self::Cloth => plain("Cloth", 1000, square).taking(10),
            Self::Thread => plain("Thread", 100, square).taking(5),
            Self::Plank => plain("Plank", 3000, Shape::rectangle(8, 1)).taking(5),
            Self::Fibre => plain("Fibre", 500, square).taking(2),
            // Emery or diamond dust in a pouch, for cutting gems (jewellery plan PR 1).
            Self::Abrasive => plain("Abrasive", 100, square).taking(2),
            // A cake of glass by its colour, and a lump of clay by its body
            // (glass and pottery plan PR 1).
            Self::Glass => plain("Glass", 1000, square).taking(5),
            Self::Clay => plain("Clay", 2000, Shape::rectangle(2, 1)).taking(2),
            Self::DragonScales => plain("Dragon Scales", 2500, Shape::rectangle(2, 1)),
            // A work piece (`shared::craft`): its form says its cells and weight.
            _ => plain("Work Piece", 1000, square).taking(crate::craft::WORK_LABOUR_PERCENT),
        }
    }
}
