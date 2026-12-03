//! Wooden furniture's rows of the table of kinds (`def.rs`, woodwork plan
//! PR 6): one row a kind of piece, its form (`furniture::FurnitureForm`)
//! saying its design, size, wood, name, cells and weight. These are only for
//! one without a form.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is a piece of wooden furniture carried as an item
    /// (`furniture::FURNITURE_KINDS`).
    pub const fn is_furniture(self) -> bool {
        matches!(
            self,
            Self::Table
                | Self::Chair
                | Self::Bench
                | Self::Workbench
                | Self::AlchemyBench
                | Self::CaskRack
                | Self::BottleRack
                | Self::BarCounter
                | Self::Chest
                | Self::Wardrobe
                | Self::Bed
                | Self::GamesTable
                | Self::StandingBarrel
                | Self::Crates
                | Self::Candles
        )
    }

    pub(super) const fn furniture_def(self) -> ItemDef {
        let (name, grams, (width, height)) = match self {
            Self::Table => ("Table", 24_000, (6, 6)),
            Self::Chair => ("Chair", 5_500, (3, 3)),
            Self::Bench => ("Bench", 14_000, (6, 3)),
            Self::Workbench => ("Workbench", 70_000, (6, 3)),
            Self::AlchemyBench => ("Alchemy Bench", 50_000, (6, 3)),
            Self::CaskRack => ("Cask Rack", 16_000, (6, 3)),
            Self::BottleRack => ("Bottle Rack", 40_000, (6, 3)),
            Self::BarCounter => ("Bar Counter", 60_000, (6, 3)),
            Self::Chest => ("Chest", 24_000, (6, 3)),
            Self::Wardrobe => ("Wardrobe", 80_000, (6, 3)),
            Self::Bed => ("Bed", 36_000, (6, 3)),
            Self::GamesTable => ("Games Table", 15_000, (3, 3)),
            Self::StandingBarrel => ("Standing Barrel", 25_000, (3, 3)),
            Self::Crates => ("Crates", 6_000, (3, 3)),
            _ => ("Candles", 1_000, (1, 2)),
        };
        plain(name, grams, Shape::rectangle(width, height))
    }
}
