//! `FurnitureForm`: a wooden piece of furniture carried as an item (woodwork
//! plan PR 6): its design, size and wood, its name and cells, and the piece
//! it becomes when put down.

use serde::{Deserialize, Serialize};

use super::super::{
    Bed, BenchStyle, ChairStyle, Furniture, Holder, Material as PieceMaterial, Piece, TableStyle,
    Wood, footprint,
};
use crate::door::Side;
use crate::item::Shape;
use crate::material::Material;

/// What a furniture item is: its design (a `Furniture`, styles and all), its
/// size (long side first, as `furniture::footprint` takes it) and the wood it
/// was made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FurnitureForm {
    pub furniture: Furniture,
    pub size: (u8, u8),
    pub wood: Material,
}

/// The most cells across or down a furniture item takes: a ground grid's width.
const MOST_CELLS: u8 = 8;

impl FurnitureForm {
    /// The piece it becomes put down with its north-west cell at `at`, facing
    /// `facing`, in the model wood nearest its own.
    pub fn piece(&self, at: (i64, i64), facing: Side) -> Piece {
        Piece {
            at,
            size: footprint(self.furniture, self.size, facing),
            facing,
            material: PieceMaterial::Wood(Wood::nearest(self.wood)),
            furniture: self.furniture,
        }
    }

    /// Whether it is a piece furnishing could make, facing some way: its
    /// design wooden and its size one the design comes in.
    pub fn is_well_made(&self) -> bool {
        super::kind_of(self.furniture).is_some()
            && super::sizes(self.furniture).contains(&self.size)
    }

    /// "Oak Trestle Table (3 × 2)": its wood and design, with its size for
    /// designs made in several.
    pub fn name(&self) -> String {
        let design = design_name(self.furniture);
        let wood = self.wood.name();
        let (long, short) = self.size;
        let sized = super::has_sizes(self.furniture)
            || matches!(
                self.furniture,
                Furniture::CaskRack { .. }
                    | Furniture::BottleRack { .. }
                    | Furniture::BarCounter { .. }
            );
        match sized {
            true => format!("{wood} {design} ({long} × {short})"),
            false => format!("{wood} {design}"),
        }
    }

    /// The cells it takes up: three a cell it covers each way, at most a
    /// ground grid's width; candles and crates smaller.
    pub fn shape(&self) -> Shape {
        let (long, short) = self.size;
        let (width, height) = match self.furniture {
            Furniture::Candles { candles } => match candles.candles() {
                1 => (1, 2),
                2 => (2, 2),
                _ => (2, 3),
            },
            Furniture::Crates { .. } => (3, 3),
            _ => (long * 3, short * 3),
        };
        Shape::rectangle(width.min(MOST_CELLS), height.min(MOST_CELLS))
    }
}

/// What a design is called, without its wood or size: "Trestle Table".
pub fn design_name(furniture: Furniture) -> String {
    match furniture {
        Furniture::Table { style } => match style {
            TableStyle::Trestle => "Trestle Table",
            TableStyle::Joined => "Joined Table",
            TableStyle::PlankLegs => "Plank-legged Table",
            TableStyle::Pedestal => "Pedestal Table",
            TableStyle::StoneSlab | TableStyle::StoneBlock => "Stone Table",
        }
        .to_owned(),
        Furniture::Chair { style, arms } => {
            let chair = match style {
                ChairStyle::Stool => "Stool",
                ChairStyle::BackStool => "Back-stool",
                ChairStyle::LadderBack => "Ladder-back Chair",
                ChairStyle::PanelBack => "Panel-back Chair",
                ChairStyle::XFrame => "X-frame Chair",
                ChairStyle::StoneBlock => "Stone Seat",
                ChairStyle::BarStool => "Bar Stool",
            };
            match arms {
                true => format!("{chair} with Arms"),
                false => chair.to_owned(),
            }
        }
        Furniture::Bench { style } => match style {
            BenchStyle::SplayedPlank => "Splayed-leg Bench",
            BenchStyle::BoardEnded => "Board-ended Bench",
            BenchStyle::LongStool => "Long Stool",
            BenchStyle::StoneSlab => "Stone Bench",
            BenchStyle::Settle => "Settle",
        }
        .to_owned(),
        Furniture::Candles { candles } => match candles.candles() {
            1 => "Candlestick",
            2 => "Pair of Candlesticks",
            _ => "Candelabrum",
        }
        .to_owned(),
        Furniture::GamesTable { game } => format!("{game:?} Table"),
        Furniture::Barrel { barrel } => match barrel {
            super::super::Barrel::Bare => "Standing Barrel",
            super::super::Barrel::Topped => "Topped Barrel",
        }
        .to_owned(),
        Furniture::Crates { crates } => match crates.count() {
            1 => "Crate".to_owned(),
            count => format!("Stack of {count} Crates"),
        },
        Furniture::Bed { bed: Bed::Basket } => "Pet Basket".to_owned(),
        Furniture::Bed { bed } => format!("{bed:?} Bed"),
        other => Holder::of(other).map_or_else(|| "Furniture".to_owned(), Holder::name),
    }
}
