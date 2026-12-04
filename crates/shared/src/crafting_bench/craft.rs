//! The crafts benches are made for: each one's length and the tools it takes.
//! Hearths (cooking plan PR 8) are benches too: the Stove, Hearth and Range;
//! the Workbench (woodwork plan PR 1) holds woodworking tools; the Forge
//! (smithing plan PR 1) the full anvil, slack tub and grindstone; the Tannery
//! (leatherwork plan PR 3) only its own Vat; the Leatherworker's Bench
//! (leatherwork plan PR 4) the leatherwork tools; the Spinning Wheel, Loom
//! and Tailor's Table (tailoring plan PR 4) tailoring's; the Jeweller's
//! Bench and Lapidary Wheel (jewellery plan PR 1) jewellery's; the Glass
//! Furnace (glass and pottery plan PR 2) glassblowing's; the Potter's Wheel
//! and Kiln (glass and pottery plan PR 3) pottery's.

use serde::{Deserialize, Serialize};

use crate::alchemy::Apparatus;
use crate::item::{Item, ItemKind};
use crate::woodwork::Tool;

use super::{
    FORGE_TOOLS, GLASS_FURNACE_TOOLS, JEWELLERS_BENCH_TOOLS, LEATHER_BENCH_TOOLS,
    POTTERS_WHEEL_TOOLS, SPINNING_WHEEL_TOOLS, TAILOR_TABLE_TOOLS, WORKBENCH_TOOLS,
};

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
    /// A wooden Spinning Wheel 1 × 1 (tailoring plan PR 4): its wheel is its
    /// own, spinning faster and finer than a Spindle (`tailoring::
    /// WHEEL_SPEED`); a place for Cards and a Spindle
    /// (`SPINNING_WHEEL_TOOLS`).
    SpinningWheel,
    /// A wooden Loom 1 × 2 (tailoring plan PR 4): its broad loom is its own,
    /// weaving wide cloth and velvet, brocade and damask; no tools.
    Loom,
    /// A wooden Tailor's Table 1 × 2 (tailoring plan PR 4): a place for the
    /// Shears, Needle and Vat (`TAILOR_TABLE_TOOLS`) and storage for cloth,
    /// thread and work pieces.
    TailorTable,
    /// A wooden Jeweller's Bench 1 × 2 (jewellery plan PR 1): a place for
    /// each jewellery tool (`JEWELLERS_BENCH_TOOLS`) and a small charcoal
    /// furnace, fired as a hearth not always lit is.
    JewellersBench,
    /// A wooden Lapidary Wheel 1 × 1 (jewellery plan PR 1): its Lap is its
    /// own, as a hearth's Oven, so it holds no tools; storage for abrasives.
    LapidaryWheel,
    /// A stone Glass Furnace 1 × 3 (glass and pottery plan PR 2), fired by
    /// kindling as a hearth is: a place for each glassblowing tool
    /// (`GLASS_FURNACE_TOOLS`) and its own lehr, as a hearth's Oven.
    GlassFurnace,
    /// A wooden Potter's Wheel 1 × 1 (glass and pottery plan PR 3): its
    /// wheel its own (Throwing only at one), a place for each carried pottery
    /// tool (`POTTERS_WHEEL_TOOLS`).
    PottersWheel,
    /// A stone Kiln 1 × 2 (glass and pottery plan PR 3), fired by kindling as
    /// a hearth is and lit for the work: its firing its own, so no tools.
    Kiln,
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
    pub const ALL: [Self; 16] = [
        Self::Alchemy,
        Self::Stove,
        Self::Hearth,
        Self::Range,
        Self::Workbench,
        Self::Forge,
        Self::Tannery,
        Self::LeatherBench,
        Self::SpinningWheel,
        Self::Loom,
        Self::TailorTable,
        Self::JewellersBench,
        Self::LapidaryWheel,
        Self::GlassFurnace,
        Self::PottersWheel,
        Self::Kiln,
    ];

    /// Its place in `ALL`, for hashes.
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&craft| craft == self)
            .unwrap_or(0)
    }

    /// "Alchemy Bench", "Stove", "Hearth", "Range", "Workbench", "Forge",
    /// "Tannery", "Leatherworker's Bench", "Spinning Wheel", "Loom",
    /// "Tailor's Table", "Jeweller's Bench", "Lapidary Wheel", "Glass Furnace",
    /// "Potter's Wheel", "Kiln".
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
            Self::SpinningWheel => "Spinning Wheel",
            Self::Loom => "Loom",
            Self::TailorTable => "Tailor's Table",
            Self::JewellersBench => "Jeweller's Bench",
            Self::LapidaryWheel => "Lapidary Wheel",
            Self::GlassFurnace => "Glass Furnace",
            Self::PottersWheel => "Potter's Wheel",
            Self::Kiln => "Kiln",
        }
    }

    /// Its bench's length along the wall, in cells (1 to 3); every bench is
    /// 1 deep. Alchemy's is 2 (owner's); hearths 1, 2 and 3 (owner's); the
    /// Workbench, Forge and Leatherworker's Bench 2 (owner's); the Tannery 3
    /// (owner's); the Spinning Wheel 1, the Loom and Tailor's Table 2; the
    /// Jeweller's Bench 2 and the Lapidary Wheel 1 (owner's); the Glass
    /// Furnace 3, the Potter's Wheel 1 and the Kiln 2 (owner's).
    pub fn length(self) -> u8 {
        match self {
            Self::Stove | Self::SpinningWheel | Self::LapidaryWheel | Self::PottersWheel => 1,
            Self::Alchemy
            | Self::Hearth
            | Self::Workbench
            | Self::Forge
            | Self::LeatherBench
            | Self::Loom
            | Self::TailorTable
            | Self::JewellersBench
            | Self::Kiln => 2,
            Self::Range | Self::Tannery | Self::GlassFurnace => 3,
        }
    }

    /// Whether it is a hearth for cooking: proper heat (`cooking::Heat::
    /// Hearth`) while lit, made of stone.
    pub fn is_hearth(self) -> bool {
        matches!(self, Self::Stove | Self::Hearth | Self::Range)
    }

    /// Whether it is fired: lit by kindling as a hearth is, or always lit,
    /// for steps needing heat (`craft::Heat`): the hearths, the Forge, the
    /// Jeweller's Bench's furnace, the Glass Furnace and the Kiln.
    pub fn is_fired(self) -> bool {
        self.is_hearth()
            || matches!(
                self,
                Self::Forge | Self::JewellersBench | Self::GlassFurnace | Self::Kiln
            )
    }

    /// Whether a household keeps it always lit (`always_lit`): every fired
    /// bench but the Jeweller's Bench, the Glass Furnace and the Kiln, lit
    /// for the work.
    pub fn kept_lit(self) -> bool {
        self.is_fired() && !matches!(self, Self::JewellersBench | Self::GlassFurnace | Self::Kiln)
    }

    /// Whether its bench is of stone: the hearths, the Forge, the Glass
    /// Furnace and the Kiln; the rest (the Jeweller's Bench with its small
    /// furnace too) are of wood.
    pub fn is_stone(self) -> bool {
        self.kept_lit() || matches!(self, Self::GlassFurnace | Self::Kiln)
    }

    /// Whether it has a storage space (`STORAGE_PLACES`): the Range, the
    /// Tailor's Table and the Lapidary Wheel.
    pub fn has_storage(self) -> bool {
        matches!(self, Self::Range | Self::TailorTable | Self::LapidaryWheel)
    }

    /// Whether its storage takes things of `kind`: a Range food (a Dish or
    /// intermediate), a Tailor's Table cloth, thread and work pieces, a
    /// Lapidary Wheel abrasives.
    pub fn stores(self, kind: ItemKind) -> bool {
        match self {
            Self::Range => matches!(kind, ItemKind::Dish | ItemKind::Intermediate),
            Self::TailorTable => {
                matches!(
                    kind,
                    ItemKind::Cloth | ItemKind::Thread | ItemKind::WorkPiece
                )
            }
            Self::LapidaryWheel => kind == ItemKind::Abrasive,
            _ => false,
        }
    }

    /// The kinds of tool its bench holds, one place each, in order: Alchemy's
    /// apparatus, the kitchen tools, nothing on a Stove, the woodworking
    /// tools, the Forge's anvil, slack tub and grindstone; nothing on a
    /// Tannery, whose Vat is its own; the leatherwork tools; Cards and a
    /// Spindle on a Spinning Wheel; nothing on a Loom; the Shears, Needle and
    /// Vat on a Tailor's Table; the jewellery tools on a Jeweller's Bench;
    /// nothing on a Lapidary Wheel, whose Lap is its own; the glassblowing
    /// tools on a Glass Furnace; the carried pottery tools on a Potter's
    /// Wheel; nothing on a Kiln, whose firing is its own.
    pub fn tools(self) -> Vec<ItemKind> {
        match self {
            Self::Alchemy => Apparatus::ALL.iter().filter_map(|a| a.item()).collect(),
            Self::Stove | Self::Tannery | Self::Loom | Self::LapidaryWheel | Self::Kiln => {
                Vec::new()
            }
            Self::Hearth | Self::Range => KITCHEN_TOOLS.to_vec(),
            Self::Workbench => WORKBENCH_TOOLS.to_vec(),
            Self::Forge => FORGE_TOOLS.to_vec(),
            Self::LeatherBench => LEATHER_BENCH_TOOLS.to_vec(),
            Self::SpinningWheel => SPINNING_WHEEL_TOOLS.to_vec(),
            Self::TailorTable => TAILOR_TABLE_TOOLS.to_vec(),
            Self::JewellersBench => JEWELLERS_BENCH_TOOLS.to_vec(),
            Self::GlassFurnace => GLASS_FURNACE_TOOLS.to_vec(),
            Self::PottersWheel => POTTERS_WHEEL_TOOLS.to_vec(),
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
