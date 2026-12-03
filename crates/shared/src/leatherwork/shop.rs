//! Where leatherwork is done and which tools it uses (leatherwork plan PR
//! 5): a Leatherworker's Bench's tools before carried ones, then a town's
//! virtual bench's (every tool at Common); and for tanning, whether a
//! Tannery's Vat is at hand with room.

use super::{LeatherStep, Tool};
use crate::item::{Inventory, Item, Quality};

/// Where a leatherworker is working.
#[derive(Clone, Copy, Debug, Default)]
pub struct Leathershop<'a> {
    /// The tools of the Leatherworker's Bench faced, if at one.
    pub bench: Option<&'a [Item]>,
    /// In a town: its virtual Leatherworker's Bench and Tannery
    /// (`crafting_bench::town_leather_bench`, `town_tannery`).
    pub town: bool,
    /// At a Tannery (faced, or a town's): its Vat.
    pub tannery: bool,
    /// Whether the Vat has room for another of this player's hides.
    pub vat_room: bool,
}

impl Leathershop<'_> {
    /// Whether it is at a Leatherworker's Bench, real or a town's (better
    /// work).
    pub fn at_bench(&self) -> bool {
        self.bench.is_some() || self.town
    }
}

/// The best quality among `items` serving as `tool`.
fn best<'a>(items: impl Iterator<Item = &'a Item>, tool: Tool) -> Option<Quality> {
    (items.filter(|item| Tool::of_item(item) == Some(tool)))
        .map(|item| item.quality.unwrap_or(Quality::Common))
        .max()
}

impl Inventory {
    /// The step `tool` makes here: the bench's best, else the best carried,
    /// else a town's at Common; `None` if it is nowhere to hand.
    pub fn leather_tool(&self, tool: Tool, shop: &Leathershop) -> Option<LeatherStep> {
        let step = |quality| LeatherStep { tool, quality };
        if let Some(quality) = shop.bench.and_then(|tools| best(tools.iter(), tool)) {
            return Some(step(Some(quality)));
        }
        let carried = self.stacks_where(|top| Tool::of_item(top) == Some(tool));
        if let Some(quality) = best(carried.map(|(stack, _)| stack.top()), tool) {
            return Some(step(Some(quality)));
        }
        shop.town.then(|| step(Some(Quality::Common)))
    }
}
