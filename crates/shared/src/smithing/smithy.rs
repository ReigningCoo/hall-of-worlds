//! Where smithing is done and which tools it uses (smithing plan PR 3): a
//! Forge's tools before carried ones, then a town's virtual Forge's (its
//! anvil, slack tub and grindstone at Common); the anvil steps on the
//! carried Small Anvil when no full anvil is to hand. Hot steps also need a
//! smith's hammer and tongs carried (owner's: needed, but not steps).

use super::{ForgeHeat, SmithStep, Step, is_smiths_hammer};
use crate::crafting_bench::town_forge_tools;
use crate::item::{Inventory, Item, ItemKind, Quality};

/// Where a smith is working.
#[derive(Clone, Copy, Debug, Default)]
pub struct Smithy<'a> {
    /// The tools of the Forge faced, if at one.
    pub bench: Option<&'a [Item]>,
    /// In a town: its virtual Forge (`crafting_bench::town_forge`).
    pub town: bool,
    /// The heat there.
    pub heat: ForgeHeat,
}

/// The best quality among `items` of `kind`.
fn best<'a>(items: impl Iterator<Item = &'a Item>, kind: ItemKind) -> Option<Quality> {
    (items.filter(|item| item.kind == kind))
        .filter_map(Item::tool_quality)
        .max()
}

impl Inventory {
    /// The best `kind` to hand here: the Forge's, else carried, else a
    /// town's at Common.
    pub fn smith_tool(&self, kind: ItemKind, smithy: &Smithy) -> Option<Quality> {
        if let Some(quality) = smithy.bench.and_then(|tools| best(tools.iter(), kind)) {
            return Some(quality);
        }
        let carried = self.stacks_where(|top| top.kind == kind);
        if let Some(quality) = best(carried.map(|(stack, _)| stack), kind) {
            return Some(quality);
        }
        let town = smithy.town && town_forge_tools().contains(&kind);
        town.then_some(Quality::Common)
    }

    /// `step` as worked here: the least quality of its tools, and whether
    /// its anvil is the carried Small Anvil (no full one to hand). `None` if
    /// a tool is nowhere to hand.
    pub fn smith_step(&self, step: Step, smithy: &Smithy) -> Option<SmithStep> {
        let mut least: Option<Quality> = None;
        let mut small_anvil = false;
        for &kind in step.tools() {
            let mut quality = self.smith_tool(kind, smithy);
            if quality.is_none() && kind == ItemKind::Anvil {
                quality = self.smith_tool(ItemKind::SmallAnvil, smithy);
                small_anvil = true;
            }
            let quality = quality?;
            least = Some(least.map_or(quality, |least| least.min(quality)));
        }
        Some(SmithStep {
            step,
            quality: least,
            small_anvil,
        })
    }

    /// Whether a smith's hammer (blunt weapons' Hammer or Sledgehammer) is
    /// carried, in the pack or in a hand.
    pub fn has_smiths_hammer(&self) -> bool {
        self.stacks_where(is_smiths_hammer).next().is_some()
            || self.worn.iter().any(is_smiths_hammer)
    }

    /// Whether tongs are carried.
    pub fn has_tongs(&self) -> bool {
        self.stacks_where(|item| item.kind == ItemKind::Tongs)
            .next()
            .is_some()
    }
}
