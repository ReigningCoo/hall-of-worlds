//! Each tool a way of repairing needs (`ToolNeed`), and where it is found
//! now (`Method::needs`): the bench faced's first, then a town's Forge's,
//! then a carried one; never a broken tool. The Repair panel shows each,
//! outlined red when none is to hand (durability plan PR 6).

use super::every::every_item;
use super::{Method, RepairMaterial, RepairPlace, RepairTool};
use crate::item::{Inventory, Item, ItemKind};
use crate::smithing::is_smiths_hammer;

use super::super::best_tool;

/// One tool a repair needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolNeed {
    /// A Forge's Grindstone or a carried Whetstone, to sharpen.
    Edge,
    /// A smith's hammer (`smithing::is_smiths_hammer`), carried.
    Hammer,
    /// A Forge's Anvil or a carried Small Anvil.
    Anvil,
    MailPliers,
    Awl,
    /// A Chisel or a Drawknife.
    Carving,
}

/// A tool needed, and the one found for it, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    pub tool: ToolNeed,
    pub found: Option<RepairTool>,
}

impl ToolNeed {
    /// "a whetstone", ... for the panel.
    pub fn word(self) -> &'static str {
        match self {
            Self::Edge => "a whetstone or a forge's grindstone",
            Self::Hammer => "a smith's hammer",
            Self::Anvil => "a small anvil or a forge's anvil",
            Self::MailPliers => "mail pliers",
            Self::Awl => "an awl",
            Self::Carving => "a chisel or a drawknife",
        }
    }

    /// The kind of item it is drawn as when none is to hand.
    pub fn kind(self) -> ItemKind {
        match self {
            Self::Edge => ItemKind::Whetstone,
            Self::Hammer => ItemKind::Hammer,
            Self::Anvil => ItemKind::SmallAnvil,
            Self::MailPliers => ItemKind::MailPliers,
            Self::Awl => ItemKind::Awl,
            Self::Carving => ItemKind::Chisel,
        }
    }

    /// The bench's (or a town Forge's) own tool standing for it, if any.
    fn bench_kind(self) -> Option<ItemKind> {
        match self {
            Self::Edge => Some(ItemKind::Grindstone),
            Self::Anvil => Some(ItemKind::Anvil),
            _ => None,
        }
    }

    /// Whether a carried `item` is one.
    fn is(self, item: &Item) -> bool {
        match self {
            Self::Edge => item.kind == ItemKind::Whetstone,
            Self::Hammer => is_smiths_hammer(item),
            Self::Anvil => item.kind == ItemKind::SmallAnvil,
            Self::MailPliers => item.kind == ItemKind::MailPliers,
            Self::Awl => item.kind == ItemKind::Awl,
            Self::Carving => matches!(item.kind, ItemKind::Chisel | ItemKind::Drawknife),
        }
    }

    /// Where one is found now: the bench's, a town Forge's, else the best
    /// carried; never a broken one.
    pub fn find(self, carried: &Inventory, place: &RepairPlace) -> Option<RepairTool> {
        if let Some(kind) = self.bench_kind() {
            let on_bench = place
                .bench
                .is_some_and(|tools| tools.has_usable(|item| item.kind == kind));
            if on_bench {
                return Some(RepairTool::Bench(kind));
            }
            if place.town_lends(kind) {
                return Some(RepairTool::Town(kind));
            }
        }
        best_tool(every_item(carried).into_iter(), |item| self.is(item))
            .map(|tool| RepairTool::Carried(tool.id))
    }
}

impl Method {
    /// The tools it needs, in order: whetstone; hammer and anvil; mail
    /// pliers; awl; chisel or drawknife; none to clean.
    pub fn tool_needs(self) -> &'static [ToolNeed] {
        match self {
            Self::Sharpen => &[ToolNeed::Edge],
            Self::Peen => &[ToolNeed::Hammer, ToolNeed::Anvil],
            Self::Mail => &[ToolNeed::MailPliers],
            Self::Stitch => &[ToolNeed::Awl],
            Self::Carve => &[ToolNeed::Carving],
            Self::Clean => &[],
        }
    }

    /// Each tool it needs, with the one found now.
    pub fn needs(self, carried: &Inventory, place: &RepairPlace) -> Vec<Need> {
        (self.tool_needs().iter())
            .map(|&tool| Need {
                tool,
                found: tool.find(carried, place),
            })
            .collect()
    }

    /// The tools it uses, or `None` without them all.
    pub fn tools(self, carried: &Inventory, place: &RepairPlace) -> Option<Vec<RepairTool>> {
        (self.needs(carried, place).into_iter())
            .map(|need| need.found)
            .collect()
    }
}

/// Whether `item` is a tool or a material some repair uses: what a hireling
/// at The Way Inn borrows from its owner's room chest (companions' home
/// plan PR 10, `companion::mending`).
pub fn helps_repair(item: &Item) -> bool {
    use ToolNeed::*;
    let tools = [Edge, Hammer, Anvil, MailPliers, Awl, Carving];
    let materials = [
        RepairMaterial::Rings,
        RepairMaterial::Thread,
        RepairMaterial::Wood,
    ];
    tools.iter().any(|tool| tool.is(item)) || materials.iter().any(|one| one.is(item))
}
