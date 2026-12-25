//! Tools wearing with use (durability plan PR 4): a little each crafting
//! step or felling, divided by the tool's toughness; a worn tool works a
//! quality step worse for each of 75%, 50% and 25% of effectiveness it has
//! fallen below, and a broken one can't be used at all.

use super::{effectiveness, material_steps, toughness};
use crate::crafting_bench::BenchTools;
use crate::item::{Inventory, Item, Quality};

/// Wear on a Common tool for one crafting step or felling, in hundredths of
/// a percent (Claude's first guess): 0.1%, so a thousand steps break it.
pub const TOOL_WEAR: u16 = 10;

impl Item {
    /// Its quality as a tool: its own (Common if it has none), a step worse
    /// below 75%, 50% and 25% effectiveness; `None` when broken.
    pub fn tool_quality(&self) -> Option<Quality> {
        if self.condition.is_broken() {
            return None;
        }
        let steps = material_steps(effectiveness(self.condition.now));
        let own = self.quality.unwrap_or(Quality::Common);
        Some((0..steps).fold(own, |quality, _| quality.worse()))
    }

    /// What one step's use wears it by: `TOOL_WEAR` ÷ its toughness, at
    /// least a hundredth.
    pub fn tool_wear(&self) -> u16 {
        (TOOL_WEAR * 100 / toughness(self.quality)).max(1)
    }
}

/// The best usable tool among `items` that `is` one: the highest
/// `tool_quality`, never a broken one. Crafts look tools up and wear them by
/// this, so the one worn is the one that counted.
pub fn best_tool<'a>(
    items: impl Iterator<Item = &'a Item>,
    is: impl Fn(&Item) -> bool,
) -> Option<&'a Item> {
    (items.filter(|item| is(item)))
        .filter_map(|item| item.tool_quality().map(|quality| (quality, item)))
        .max_by_key(|(quality, _)| *quality)
        .map(|(_, item)| item)
}

impl Inventory {
    /// The best usable carried tool that `is` one (`best_tool`): in a stack of
    /// alike ones the top, until it has worn to a worse quality than the rest.
    pub fn best_carried_tool(&self, is: impl Fn(&Item) -> bool) -> Option<&Item> {
        let stacks = self.stacks_where(&is).map(|(stack, _)| stack);
        best_tool(stacks.flat_map(Item::members), &is)
    }

    /// Wears the best usable carried tool that `is` one by a step's use.
    /// Whether one was worn.
    pub fn wear_carried_tool(&mut self, is: impl Fn(&Item) -> bool) -> bool {
        let Some(tool) = self.best_carried_tool(is) else {
            return false;
        };
        let (id, amount) = (tool.id, tool.tool_wear());
        self.wear_down(id, amount)
    }

    /// Wears the one-handed axe held (`held_axe_item`) by a blow's use:
    /// felling and cutting kindling. Whether it was worn.
    pub fn wear_held_axe(&mut self) -> bool {
        let Some(axe) = self.held_axe_item() else {
            return false;
        };
        let (id, amount) = (axe.id, axe.tool_wear());
        self.wear_down(id, amount)
    }
}

impl BenchTools {
    /// Whether it holds a usable tool that `is` one.
    pub fn has_usable(&self, is: impl Fn(&Item) -> bool) -> bool {
        best_tool(self.tools().iter(), is).is_some()
    }

    /// Wears its best usable tool that `is` one by a step's use. Whether one
    /// was worn.
    pub fn wear_tool(&mut self, is: impl Fn(&Item) -> bool) -> bool {
        let Some(tool) = best_tool(self.tools().iter(), is) else {
            return false;
        };
        let (id, amount) = (tool.id, tool.tool_wear());
        (self.tools_mut().iter_mut())
            .find(|tool| tool.id == id)
            .is_some_and(|tool| tool.wear_down(amount))
    }
}
