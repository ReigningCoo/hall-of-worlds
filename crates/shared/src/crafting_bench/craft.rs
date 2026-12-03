//! The crafts benches are made for: each one's length and the tools it takes.
//! Hearths (cooking plan PR 8) are benches too: the Stove, Hearth and Range;
//! the Workbench (woodwork plan PR 1) holds woodworking tools; the Forge
//! (smithing plan PR 1) the full anvil, slack tub and grindstone; the Tannery
//! (leatherwork plan PR 3) only its own Vat; the Leatherworker's Bench
//! (leatherwork plan PR 4) the leatherwork tools.

use serde::{Deserialize, Serialize};

use crate::alchemy::Apparatus;
use crate::item::{Item, ItemKind};
use crate::woodwork::Tool;

use super::{FORGE_TOOLS, LEATHER_BENCH_TOOLS, WORKBENCH_TOOLS};

/// A craft a bench is for. New ones go at the end (saved and sent by index).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Craft {
    Alchemy,
    /// A hearth 1 × 1: a stove (with its oven) and nothing else.
    Stove,
    /// A hearth 1 × 2: a stove and a place for each kitchen tool.
    Hearth,
    /// A hearth 1 × 3: a Hearth with drawers, a storage space for leaving
    /// food to rest or prove (`STORAGE_PLACES`).
    Range,
    /// A wooden Workbench 1 × 2 (woodwork plan PR 1): a place for each
    /// woodworking tool (`WORKBENCH_TOOLS`) and its own Lathe.
    Workbench,
    /// A stone Forge 1 × 2 (smithing plan PR 1), fired as a hearth is: a
    /// place for the Anvil, Slack Tub and Grindstone (`FORGE_TOOLS`).
    Forge,
    /// A wooden Tannery 1 × 3 (leatherwork plan PR 3): its Vat is its own,
    /// as a hearth's Oven, so it holds no tools; hides soak in it
    /// (`shared::tanning`).
    Tannery,
    /// A wooden Leatherworker's Bench 1 × 2 (leatherwork plan PR 4): a
    /// place for each leatherwork tool (`LEATHER_BENCH_TOOLS`).
    LeatherBench,
}

/// The kitchen tools a Hearth or Range holds, one place each, in order
/// (cooking's Pan, Cauldron, Bowl, Sieve, Knife and Mortar; the Oven is the
/// hearth's own).
pub const KITCHEN_TOOLS: [ItemKind; 6] = [
    ItemKind::Pan,
    ItemKind::Cauldron,
    ItemKind::Bowl,
    ItemKind::Sieve,
    ItemKind::Knife,
    ItemKind::MortarAndPestle,
];

impl Craft {
    pub const ALL: [Self; 8] = [
        Self::Alchemy,
        Self::Stove,
        Self::Hearth,
        Self::Range,
        Self::Workbench,
        Self::Forge,
        Self::Tannery,
        Self::LeatherBench,
    ];

    /// Its place in `ALL`, for hashes.
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&craft| craft == self)
            .unwrap_or(0)
    }

    /// "Alchemy Bench", "Stove", "Hearth", "Range", "Workbench", "Forge",
    /// "Tannery", "Leatherworker's Bench".
    pub fn name(self) -> &'static str {
        match self {
            Self::Alchemy => "Alchemy Bench",
            Self::Stove => "Stove",
            Self::Hearth => "Hearth",
            Self::Range => "Range",
            Self::Workbench => "Workbench",
            Self::Forge => "Forge",
            Self::Tannery => "Tannery",
            Self::LeatherBench => "Leatherworker's Bench",
        }
    }

    /// Its bench's length along the wall, in cells (1 to 3); every bench is
    /// 1 deep. Alchemy's is 2 (owner's); hearths 1, 2 and 3 (owner's); the
    /// Workbench, Forge and Leatherworker's Bench 2 (owner's); the Tannery 3
    /// (owner's).
    pub fn length(self) -> u8 {
        match self {
            Self::Stove => 1,
            Self::Alchemy | Self::Hearth | Self::Workbench | Self::Forge | Self::LeatherBench => 2,
            Self::Range | Self::Tannery => 3,
        }
    }

    /// Whether it is a hearth for cooking: proper heat (`cooking::Heat::
    /// Hearth`) while lit, made of stone.
    pub fn is_hearth(self) -> bool {
        matches!(self, Self::Stove | Self::Hearth | Self::Range)
    }

    /// Whether it is fired: lit by kindling as a hearth is, or always lit,
    /// for steps needing heat (`craft::Heat`): the hearths and the Forge; a
    /// kiln or furnace a craft adds says so here.
    pub fn is_fired(self) -> bool {
        self.is_hearth() || self == Self::Forge
    }

    /// Whether its bench is of stone: the fired ones (hearths and the Forge);
    /// the rest are of wood.
    pub fn is_stone(self) -> bool {
        self.is_fired()
    }

    /// Whether it has a storage space (`STORAGE_PLACES`): only the Range.
    pub fn has_storage(self) -> bool {
        self == Self::Range
    }

    /// The kinds of tool its bench holds, one place each, in order: Alchemy's
    /// apparatus, the kitchen tools, nothing on a Stove, the woodworking
    /// tools, the Forge's anvil, slack tub and grindstone; nothing on a
    /// Tannery, whose Vat is its own; the leatherwork tools.
    pub fn tools(self) -> Vec<ItemKind> {
        match self {
            Self::Alchemy => Apparatus::ALL.iter().filter_map(|a| a.item()).collect(),
            Self::Stove | Self::Tannery => Vec::new(),
            Self::Hearth | Self::Range => KITCHEN_TOOLS.to_vec(),
            Self::Workbench => WORKBENCH_TOOLS.to_vec(),
            Self::Forge => FORGE_TOOLS.to_vec(),
            Self::LeatherBench => LEATHER_BENCH_TOOLS.to_vec(),
        }
    }

    /// Whether its bench takes a tool of `kind`.
    pub fn takes(self, kind: ItemKind) -> bool {
        self.tools().contains(&kind)
    }

    /// Whether its bench takes this item as a tool: one of a kind it takes,
    /// and on a Workbench a woodworking tool itself (an axe one-handed, a
    /// hammer the Mallet: `woodwork::Tool::of_item`).
    pub fn takes_item(self, item: &Item) -> bool {
        self.takes(item.kind) && (self != Self::Workbench || Tool::of_item(item).is_some())
    }
}
