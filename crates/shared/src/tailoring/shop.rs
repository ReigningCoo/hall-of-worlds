//! Where tailoring is done and which tools it uses (tailoring plan PR 5): a
//! bench's tools before carried ones, then a town's virtual workshop's
//! (every tool at Common, `crafting_bench::town_tailor_tools`); whether the
//! work is at a Loom (wide cloth, the fancy weaves) or a Spinning Wheel
//! (finer, quicker spinning), and whether a Vat there is heated.

use super::{TailorStep, Tool};
use crate::crafting_bench::Craft;
use crate::item::{Inventory, Item, Quality};

/// Where a tailor is working.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tailorshop<'a> {
    /// The tools of the tailoring bench faced, if at one.
    pub bench: Option<&'a [Item]>,
    /// Which bench that is.
    pub craft: Option<Craft>,
    /// In a town: its virtual tailor's workshop, all three benches
    /// (`crafting_bench::town_tailor`).
    pub town: bool,
    /// A lit fire to heat a Vat: one faced, a campfire by the bench, or a
    /// town's.
    pub heat: bool,
}

impl Tailorshop<'_> {
    /// Whether it is at a bench, real or a town's (better work).
    pub fn at_bench(&self) -> bool {
        self.bench.is_some() || self.town
    }

    /// Whether a Loom is to hand (`Process::loom`).
    pub fn loom(&self) -> bool {
        self.craft == Some(Craft::Loom) || self.town
    }

    /// Whether a Spinning Wheel is to hand (`Process::wheel`).
    pub fn wheel(&self) -> bool {
        self.craft == Some(Craft::SpinningWheel) || self.town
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
    pub fn tailor_tool(&self, tool: Tool, shop: &Tailorshop) -> Option<TailorStep> {
        let step = |quality| TailorStep { tool, quality };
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
