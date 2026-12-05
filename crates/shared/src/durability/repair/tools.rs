//! The tools a repair uses (found by `need.rs`), and the small materials
//! some use (owner): rings, thread, a little wood.

use super::Method;
use super::every::every_item;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind};
use crate::smithing::Blank;
use crate::stock::Stock;

/// A tool a repair uses, worn by it as a crafting step wears one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairTool {
    /// A carried (or held) tool, by id.
    Carried(Id),
    /// The bench's own tool of this kind: a Forge's Grindstone or Anvil.
    Bench(ItemKind),
    /// A town's virtual Forge's tool of this kind, which never wears.
    Town(ItemKind),
}

/// A small material a repair uses up, by weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RepairMaterial {
    /// A coil of smith's rings (`smithing::Blank::Rings`), for mail.
    Rings,
    /// Thread, for leather and cloth.
    Thread,
    /// A plank of any wood, for patching.
    Wood,
}

impl RepairMaterial {
    /// "rings", "thread", "wood", for refusals and the panel.
    pub fn word(self) -> &'static str {
        match self {
            Self::Rings => "rings",
            Self::Thread => "thread",
            Self::Wood => "wood",
        }
    }

    /// Whether `item` is one: a rings work piece, or stock of the right kind.
    pub fn is(self, item: &Item) -> bool {
        match self {
            Self::Rings => {
                (item.work()).is_some_and(|work| Blank::of_piece(work) == Some(Blank::Rings))
            }
            Self::Thread => item.stock().is_some_and(|form| form.stock == Stock::Thread),
            Self::Wood => item.stock().is_some_and(|form| form.stock == Stock::Plank),
        }
    }

    /// How much one carried piece holds, in grams.
    pub fn grams(item: &Item) -> u32 {
        (item.stock().map(|form| form.grams))
            .or_else(|| item.work().map(|work| work.grams))
            .unwrap_or(0)
    }
}

impl Method {
    /// The material it uses, if any.
    pub fn material(self) -> Option<RepairMaterial> {
        match self {
            Self::Mail => Some(RepairMaterial::Rings),
            Self::Stitch => Some(RepairMaterial::Thread),
            Self::Carve => Some(RepairMaterial::Wood),
            Self::Sharpen | Self::Peen | Self::Clean => None,
        }
    }
}

/// The carried piece of `material` holding the most, as (id, grams).
pub(super) fn material_piece(carried: &Inventory, material: RepairMaterial) -> Option<(Id, u32)> {
    (every_item(carried).into_iter())
        .filter(|item| material.is(item))
        .map(|item| (item.id, RepairMaterial::grams(item)))
        .max_by_key(|&(id, grams)| (grams, std::cmp::Reverse(id)))
}
