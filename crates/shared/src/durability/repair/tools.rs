//! What each way of repairing needs (owner): its tools, carried or on the
//! crafting bench faced, and the small materials some use (rings, thread, a
//! little wood).

use super::Method;
use super::every::every_item;
use crate::crafting_bench::BenchTools;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind};
use crate::smithing::{Blank, is_smiths_hammer};
use crate::stock::Stock;

use super::super::best_tool;

/// A tool a repair uses, worn by it as a crafting step wears one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairTool {
    /// A carried (or held) tool, by id.
    Carried(Id),
    /// The bench's own tool of this kind: a Forge's Grindstone or Anvil.
    Bench(ItemKind),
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

    /// The tools it needs, or `None` without them: a Forge's Grindstone or a
    /// carried Whetstone to sharpen; a smith's hammer with a Forge's Anvil
    /// or a carried Small Anvil to peen; Mail Pliers; an Awl; a Chisel or
    /// Drawknife. Cleaning needs none. A bench's tool is used before a
    /// carried one; never a broken tool.
    pub fn tools(self, carried: &Inventory, bench: Option<&BenchTools>) -> Option<Vec<RepairTool>> {
        let on_bench = |kind: ItemKind| {
            bench
                .filter(|tools| tools.has_usable(|item| item.kind == kind))
                .map(|_| RepairTool::Bench(kind))
        };
        let own = |is: &dyn Fn(&Item) -> bool| {
            best_tool(every_item(carried).into_iter(), is).map(|tool| RepairTool::Carried(tool.id))
        };
        let of_kind = |kind: ItemKind| own(&|item: &Item| item.kind == kind);
        Some(match self {
            Self::Sharpen => {
                vec![on_bench(ItemKind::Grindstone).or_else(|| of_kind(ItemKind::Whetstone))?]
            }
            Self::Peen => {
                let hammer = own(&is_smiths_hammer)?;
                let anvil = on_bench(ItemKind::Anvil).or_else(|| of_kind(ItemKind::SmallAnvil))?;
                vec![hammer, anvil]
            }
            Self::Mail => vec![of_kind(ItemKind::MailPliers)?],
            Self::Stitch => vec![of_kind(ItemKind::Awl)?],
            Self::Carve => {
                let is = |item: &Item| matches!(item.kind, ItemKind::Chisel | ItemKind::Drawknife);
                vec![own(&is)?]
            }
            Self::Clean => Vec::new(),
        })
    }
}

/// The carried piece of `material` holding the most, as (id, grams).
pub(super) fn material_piece(carried: &Inventory, material: RepairMaterial) -> Option<(Id, u32)> {
    (every_item(carried).into_iter())
        .filter(|item| material.is(item))
        .map(|item| (item.id, RepairMaterial::grams(item)))
        .max_by_key(|&(id, grams)| (grams, std::cmp::Reverse(id)))
}
