//! What a wooden piece of furniture weighs: grams for its design in oak
//! (Claude's first guesses), scaled by its wood's density.

use super::super::{Barrel, Bed, BenchStyle, ChairStyle, Furniture};
use super::FurnitureForm;
use crate::bar::BarKind;
use crate::bottle_rack::BottleRackKind;
use crate::cask::CaskSize;
use crate::crafting_bench::Craft;

/// Oak's density (`material::Wood::density`), which the grams below are for.
const OAK_DENSITY: u32 = 7;

impl FurnitureForm {
    /// What it weighs, in grams.
    pub fn grams(&self) -> u32 {
        let (long, short) = self.size;
        let cells = long as u32 * short as u32;
        let oak = in_oak(self.furniture, cells);
        let density = self.wood.wood().map_or(OAK_DENSITY, |wood| wood.density);
        (oak * density / OAK_DENSITY).max(1)
    }
}

/// Grams of a design covering `cells`, made of oak.
fn in_oak(furniture: Furniture, cells: u32) -> u32 {
    match furniture {
        Furniture::Table { .. } => 12_000 * cells,
        Furniture::Chair { style, arms } => {
            let chair = match style {
                ChairStyle::Stool => 3_000,
                ChairStyle::BarStool => 5_000,
                _ => 5_500,
            };
            chair + if arms { 1_500 } else { 0 }
        }
        Furniture::Bench { style } => match style {
            BenchStyle::Settle => 20_000 * cells,
            _ => 7_000 * cells,
        },
        Furniture::CraftingBench { craft } => match craft {
            Craft::Workbench => 35_000 * cells,
            _ => 25_000 * cells,
        },
        Furniture::CaskRack { rack } => match rack.size {
            CaskSize::Tun => 40_000 * cells,
            CaskSize::Pin | CaskSize::Firkin | CaskSize::Kilderkin => 8_000 * cells,
            _ => 10_000 * cells,
        },
        Furniture::BottleRack { rack } => match rack.kind {
            BottleRackKind::Wine => 20_000 * cells,
            BottleRackKind::Spirit => 5_000 * cells,
        },
        Furniture::BarCounter { counter } => match counter.kind {
            BarKind::Single => 30_000 * cells,
            BarKind::Double => 40_000 * cells,
            BarKind::Flap => 10_000,
        },
        Furniture::Candles { candles } => 1_000 * candles.candles() as u32,
        Furniture::GamesTable { .. } => 15_000,
        Furniture::Barrel { barrel } => match barrel {
            Barrel::Bare => 25_000,
            Barrel::Topped => 28_000,
        },
        Furniture::Crates { crates } => 6_000 * crates.count() as u32,
        Furniture::Bed { bed: Bed::Basket } => 2_000,
        Furniture::Bed { .. } => 18_000 * cells,
        Furniture::Chest { .. } => 12_000 * cells,
        Furniture::Wardrobe { .. } => 40_000 * cells,
        // Not carried: stone and cloth.
        Furniture::Fireplace { .. } | Furniture::Sacks { .. } | Furniture::Astrolabe => {
            10_000 * cells
        }
    }
}
