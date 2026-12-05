//! Where a repair is done, besides what is carried (durability plan PR 6):
//! the crafting bench faced, a town's virtual Forge, and the items lying in
//! reach. Both sides build one the same way: the server from the visit and
//! the ground, the client from what it was told.

use crate::crafting_bench::{BenchTools, town_forge_tools};
use crate::item::{Item, ItemKind};

/// What there is to work at and on, beside what is carried.
#[derive(Clone, Copy, Debug, Default)]
pub struct RepairPlace<'a> {
    /// The crafting bench faced, if any: its tools are repaired (cleaned)
    /// and lend a Forge's Grindstone and Anvil.
    pub bench: Option<&'a BenchTools>,
    /// In a town: its virtual Forge lends a Grindstone and an Anvil, which
    /// never wear (`crafting_bench::town_forge`).
    pub town_forge: bool,
    /// Items lying in reach, each on its own (a stack is passed over):
    /// repaired where they lie.
    pub lying: &'a [Item],
}

impl<'a> RepairPlace<'a> {
    /// Only the bench faced, if any.
    pub fn at(bench: Option<&'a BenchTools>) -> Self {
        Self {
            bench,
            ..Self::default()
        }
    }

    /// The bench's tools, if any.
    pub fn bench_tools(&self) -> &'a [Item] {
        self.bench.map(BenchTools::tools).unwrap_or_default()
    }

    /// The items lying in reach that repair can work on: alone, not stacks.
    pub fn lying_items(&self) -> impl Iterator<Item = &'a Item> {
        self.lying.iter().filter(|item| item.above.is_empty())
    }

    /// Whether a town's Forge lends a tool of `kind`.
    pub fn town_lends(&self, kind: ItemKind) -> bool {
        self.town_forge && town_forge_tools().contains(&kind)
    }
}
