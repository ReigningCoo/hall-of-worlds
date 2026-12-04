//! Where jewellery is made and which tools it uses (jewellery plan PR 3): a
//! Jeweller's Bench's tools before carried ones, then a town's virtual
//! Jeweller's Bench's (every tool at Common); the Lap only at a Lapidary
//! Wheel, real or a town's; the heat to hand (`Heat`); and the abrasives
//! lying in a Lapidary Wheel's storage.

use super::{Heat, JewelStep, Row, Tool};
use crate::item::{Inventory, Item, Quality};

/// Where a jeweller is working.
#[derive(Clone, Copy, Debug, Default)]
pub struct Jewelshop<'a> {
    /// The tools of the Jeweller's Bench faced, if at one.
    pub bench: Option<&'a [Item]>,
    /// In a town with a Jeweller: its virtual Jeweller's Bench
    /// (`crafting_bench::town_jewellers_bench`).
    pub town: bool,
    /// At a Lapidary Wheel, real (faced) or a town's with a Gem Cutter.
    pub lapidary: bool,
    /// What lies in the storage of the Lapidary Wheel faced.
    pub storage: &'a [Item],
    pub heat: Heat,
}

impl Jewelshop<'_> {
    /// Whether it is at a bench, real or a town's (better work).
    pub fn at_bench(&self) -> bool {
        self.bench.is_some() || self.town || self.lapidary
    }
}

/// The best quality among `items` serving as `tool`.
fn best<'a>(items: impl Iterator<Item = &'a Item>, tool: Tool) -> Option<Quality> {
    (items.filter(|item| tool.item() == Some(item.kind)))
        .map(|item| item.quality.unwrap_or(Quality::Common))
        .max()
}

impl Inventory {
    /// The step `tool` makes in `row` here: the bench's best, else the best
    /// carried, else a town's at Common; the Lap at a Lapidary Wheel; `None`
    /// if it is nowhere to hand.
    pub fn jewel_tool(&self, tool: Tool, row: Row, shop: &Jewelshop) -> Option<JewelStep> {
        let step = |quality| JewelStep { tool, row, quality };
        if tool == Tool::Lap {
            return shop.lapidary.then(|| step(None));
        }
        if let Some(quality) = shop.bench.and_then(|tools| best(tools.iter(), tool)) {
            return Some(step(Some(quality)));
        }
        let carried = self.stacks_where(|top| tool.item() == Some(top.kind));
        if let Some(quality) = best(carried.map(|(stack, _)| stack.top()), tool) {
            return Some(step(Some(quality)));
        }
        shop.town.then(|| step(Some(Quality::Common)))
    }
}
