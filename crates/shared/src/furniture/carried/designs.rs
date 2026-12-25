//! Which wooden pieces each kind of furniture item is (woodwork plan PR 6):
//! the kind of item a piece is carried as, and every design and size a kind
//! may be made in. Stone pieces (hearths, fireplaces, stone styles) wait for
//! masonry; sacks are cloth.

use super::super::{
    ASTROLABE_LENGTH, Barrel, Bed, BenchStyle, Candles, ChairStyle, Crates, Furniture, TableStyle,
};
use crate::bar::BarCounter;
use crate::board_game::BoardGame;
use crate::bottle_rack::BottleRack;
use crate::cask_rack::CaskRack;
use crate::chest::{Chest, Wardrobe};
use crate::crafting_bench::Craft;
use crate::item::ItemKind;

/// Every kind of furniture item, in the order the panels list them.
pub const FURNITURE_KINDS: [ItemKind; 15] = [
    ItemKind::Table,
    ItemKind::Chair,
    ItemKind::Bench,
    ItemKind::Bed,
    ItemKind::Chest,
    ItemKind::Wardrobe,
    ItemKind::GamesTable,
    ItemKind::StandingBarrel,
    ItemKind::Crates,
    ItemKind::Candles,
    ItemKind::CaskRack,
    ItemKind::BottleRack,
    ItemKind::BarCounter,
    ItemKind::Workbench,
    ItemKind::AlchemyBench,
];

/// The kind of item `furniture` is carried as: `None` for stone pieces,
/// hearths, fireplaces and sacks.
pub fn kind_of(furniture: Furniture) -> Option<ItemKind> {
    if furniture.is_stone() {
        return None;
    }
    Some(match furniture {
        Furniture::Table { .. } => ItemKind::Table,
        Furniture::Chair { .. } => ItemKind::Chair,
        Furniture::Bench { .. } => ItemKind::Bench,
        Furniture::CraftingBench {
            craft: Craft::Workbench,
        } => ItemKind::Workbench,
        Furniture::CraftingBench {
            craft: Craft::Alchemy,
        } => ItemKind::AlchemyBench,
        Furniture::CraftingBench { .. } => return None,
        Furniture::CaskRack { .. } => ItemKind::CaskRack,
        Furniture::BottleRack { .. } => ItemKind::BottleRack,
        Furniture::BarCounter { .. } => ItemKind::BarCounter,
        Furniture::Fireplace { .. } | Furniture::Sacks { .. } | Furniture::Astrolabe => {
            return None;
        }
        Furniture::Candles { .. } => ItemKind::Candles,
        Furniture::GamesTable { .. } => ItemKind::GamesTable,
        Furniture::Barrel { .. } => ItemKind::StandingBarrel,
        Furniture::Crates { .. } => ItemKind::Crates,
        Furniture::Bed { .. } => ItemKind::Bed,
        Furniture::Chest { .. } => ItemKind::Chest,
        Furniture::Wardrobe { .. } => ItemKind::Wardrobe,
    })
}

/// Every design a kind of furniture item may be made as, wooden only: empty
/// for other kinds.
pub fn designs(kind: ItemKind) -> Vec<Furniture> {
    use Furniture as F;
    match kind {
        ItemKind::Table => (TableStyle::WOOD.into_iter())
            .map(|style| F::Table { style })
            .collect(),
        ItemKind::Chair => (ChairStyle::ALL.into_iter())
            .filter(|&style| style != ChairStyle::StoneBlock)
            .flat_map(|style| {
                let arms: &[bool] = match style {
                    ChairStyle::BarStool => &[false],
                    _ => &[false, true],
                };
                arms.iter().map(move |&arms| F::Chair { style, arms })
            })
            .collect(),
        ItemKind::Bench => (BenchStyle::ALL.into_iter())
            .filter(|&style| style != BenchStyle::StoneSlab)
            .map(|style| F::Bench { style })
            .collect(),
        ItemKind::Workbench => vec![F::CraftingBench {
            craft: Craft::Workbench,
        }],
        ItemKind::AlchemyBench => vec![F::CraftingBench {
            craft: Craft::Alchemy,
        }],
        ItemKind::CaskRack => (CaskRack::all().into_iter())
            .map(|rack| F::CaskRack { rack })
            .collect(),
        ItemKind::BottleRack => (BottleRack::all().into_iter())
            .map(|rack| F::BottleRack { rack })
            .collect(),
        ItemKind::BarCounter => (BarCounter::all().into_iter())
            .map(|counter| F::BarCounter { counter })
            .collect(),
        ItemKind::Candles => (Candles::ALL.into_iter())
            .map(|candles| F::Candles { candles })
            .collect(),
        ItemKind::GamesTable => (BoardGame::ALL.into_iter())
            .map(|game| F::GamesTable { game })
            .collect(),
        ItemKind::StandingBarrel => (Barrel::ALL.into_iter())
            .map(|barrel| F::Barrel { barrel })
            .collect(),
        ItemKind::Crates => (Crates::ALL.into_iter())
            .map(|crates| F::Crates { crates })
            .collect(),
        ItemKind::Bed => Bed::ALL.into_iter().map(|bed| F::Bed { bed }).collect(),
        ItemKind::Chest => (Chest::ALL.into_iter())
            .map(|chest| F::Chest { chest })
            .collect(),
        ItemKind::Wardrobe => (Wardrobe::ALL.into_iter())
            .map(|wardrobe| F::Wardrobe { wardrobe })
            .collect(),
        _ => Vec::new(),
    }
}

/// The sizes (long side first) a design may be made in: a table 1 × 1 to
/// 3 × 2 (a pedestal only 1 × 1 and 2 × 1), a bench 1 to 3 long; anything
/// else its one size.
pub fn sizes(furniture: Furniture) -> Vec<(u8, u8)> {
    match furniture {
        Furniture::Table { style } => (1..=3u8)
            .flat_map(|long| (1..=long.min(2)).map(move |short| (long, short)))
            .filter(|&size| style.fits(size))
            .collect(),
        Furniture::Bench { .. } => (1..=3).map(|long| (long, 1)).collect(),
        other => vec![one_size(other)],
    }
}

/// Whether a design has more than one size to choose from.
pub fn has_sizes(furniture: Furniture) -> bool {
    matches!(furniture, Furniture::Table { .. } | Furniture::Bench { .. })
}

/// The one size (long side first) of a design that has no choice of sizes.
fn one_size(furniture: Furniture) -> (u8, u8) {
    match furniture {
        Furniture::CraftingBench { craft } => (craft.length(), 1),
        Furniture::CaskRack { rack } => (rack.length, 1),
        Furniture::BottleRack { rack } => (rack.length, 1),
        Furniture::BarCounter { counter } => (counter.length, 1),
        Furniture::Fireplace { fireplace } => (fireplace.length, 1),
        Furniture::Astrolabe => (ASTROLABE_LENGTH, 1),
        Furniture::Bed { bed } => (bed.length(), bed.width()),
        Furniture::Chest { chest } => (chest.length(), 1),
        Furniture::Wardrobe { wardrobe } => (wardrobe.length(), 1),
        _ => (1, 1),
    }
}
