//! Where woodwork is done and which tools it uses (woodwork plan PR 3): a
//! Workbench's tools before carried ones, then a town's virtual Workbench's
//! (every tool at Common); the Lathe only at a Workbench, real or a town's.

use super::{Tool, WoodStep};
use crate::item::{Inventory, Item, Quality};

/// Where a woodworker is working.
#[derive(Clone, Copy, Debug, Default)]
pub struct Workshop<'a> {
    /// The tools of the Workbench faced, if at one.
    pub bench: Option<&'a [Item]>,
    /// In a town: its virtual Workbench (`crafting_bench::town_workbench`).
    pub town: bool,
    /// At a lit fire (a campfire, hearth or fireplace faced, or a town's
    /// hearth): the Mallet's bending, hardening and toasting.
    pub fire: bool,
    /// Today's game day (`game_day`), for green wood.
    pub today: u64,
    /// What the order names that lies in reach rather than carried: logs
    /// are heavy, so processed where they lie, and parts may lie too.
    pub lying: &'a [Item],
}

/// Where a tool a step uses comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolFrom {
    /// On the Workbench.
    Bench,
    /// Carried.
    Carried,
    /// A town's virtual Workbench, or a Workbench's own Lathe.
    Workshop,
}

impl Workshop<'_> {
    /// Whether it is at a Workbench, real or a town's.
    pub fn workbench(&self) -> bool {
        self.bench.is_some() || self.town
    }

    /// As the rules take it.
    pub fn place(&self) -> super::Place {
        super::Place {
            workbench: self.workbench(),
            fire: self.fire,
        }
    }
}

/// The best quality among `items` serving as `tool`.
fn best<'a>(items: impl Iterator<Item = &'a Item>, tool: Tool) -> Option<Quality> {
    (items.filter(|item| Tool::of_item(item) == Some(tool)))
        .map(|item| item.quality.unwrap_or(Quality::Common))
        .max()
}

impl Inventory {
    /// The step `tool` makes here and where its tool comes from: the
    /// Workbench's best, else the best carried, else a town's at Common;
    /// the Lathe at any Workbench. `None` if it is nowhere to hand.
    pub fn woodwork_tool(&self, tool: Tool, shop: &Workshop) -> Option<(WoodStep, ToolFrom)> {
        let step = |quality| WoodStep { tool, quality };
        if tool == Tool::Lathe {
            return shop.workbench().then_some((step(None), ToolFrom::Workshop));
        }
        if let Some(quality) = shop.bench.and_then(|tools| best(tools.iter(), tool)) {
            return Some((step(Some(quality)), ToolFrom::Bench));
        }
        let carried = self.stacks_where(|top| Tool::of_item(top) == Some(tool));
        if let Some(quality) = best(carried.map(|(stack, _)| stack.top()), tool) {
            return Some((step(Some(quality)), ToolFrom::Carried));
        }
        let town = Some((step(Some(Quality::Common)), ToolFrom::Workshop));
        town.filter(|_| shop.town)
    }

    /// A carried item by id (not the bin), as one taken from it would be.
    pub fn carried_piece(&self, id: crate::id::Id) -> Option<&Item> {
        self.find(id).filter(|_| !self.in_bin(id))
    }

    /// An item the order names: carried, else lying in reach (`lying`).
    pub fn woodwork_piece<'a>(
        &'a self,
        id: crate::id::Id,
        shop: &Workshop<'a>,
    ) -> Option<&'a Item> {
        let lying = || shop.lying.iter().find(|item| item.id == id);
        self.carried_piece(id).or_else(lying)
    }
}
