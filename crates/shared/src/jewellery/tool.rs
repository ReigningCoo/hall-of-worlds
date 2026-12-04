//! The eight jewellery tools, each with its own sub-skill (jewellery plan,
//! owner 2026-12-01). Seven are items, carried or put on a Jeweller's Bench
//! (`crafting_bench::JEWELLERS_BENCH_TOOLS`); the Crucible and Draw Plate
//! are Smithing's own. The Lap is the Lapidary Wheel's own, as a hearth's
//! Oven, not an item.

use serde::{Deserialize, Serialize};

use super::skills::{
    BURNISHING, CASTING, ENGRAVING, FORMING, GEM_CUTTING, LINKING, SOLDERING, WIREDRAWING,
};
use crate::item::{Item, ItemKind};

/// One jewellery tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tool {
    /// Smithing's Crucible: melts metal, casts a bar, a mount or a charm.
    Crucible,
    /// Smithing's Draw Plate: a bar drawn into wire.
    DrawPlate,
    /// The Jeweller's Hammer with its mandrel: bands, sizes, torcs.
    Hammer,
    /// Pliers: links, twisting, jump rings, bails.
    Pliers,
    /// The Blowpipe: soldering joins, settings and bails.
    Blowpipe,
    /// The Graver: engraving, beast heads, seats for stones.
    Graver,
    /// The Burnisher: setting gems, polishing, the last step.
    Burnisher,
    /// The Lapidary Wheel's own Lap: cutting gems with an abrasive.
    Lap,
    // New tools go at the end: messages carry one by its place in this list.
}

impl Tool {
    pub const ALL: [Self; 8] = [
        Self::Crucible,
        Self::DrawPlate,
        Self::Hammer,
        Self::Pliers,
        Self::Blowpipe,
        Self::Graver,
        Self::Burnisher,
        Self::Lap,
    ];

    /// "Crucible", "Draw Plate", "Jeweller's Hammer", "Pliers", "Blowpipe",
    /// "Graver", "Burnisher", "Lap".
    pub fn name(self) -> &'static str {
        match self {
            Self::Crucible => "Crucible",
            Self::DrawPlate => "Draw Plate",
            Self::Hammer => "Jeweller's Hammer",
            Self::Pliers => "Pliers",
            Self::Blowpipe => "Blowpipe",
            Self::Graver => "Graver",
            Self::Burnisher => "Burnisher",
            Self::Lap => "Lap",
        }
    }

    /// Its sub-skill's path in the skill tree, under Jewellery.
    pub fn sub_skill(self) -> &'static str {
        match self {
            Self::Crucible => CASTING,
            Self::DrawPlate => WIREDRAWING,
            Self::Hammer => FORMING,
            Self::Pliers => LINKING,
            Self::Blowpipe => SOLDERING,
            Self::Graver => ENGRAVING,
            Self::Burnisher => BURNISHING,
            Self::Lap => GEM_CUTTING,
        }
    }

    /// The kind of item it is, or `None` for the Lap, a Lapidary Wheel's own.
    pub fn item(self) -> Option<ItemKind> {
        match self {
            Self::Crucible => Some(ItemKind::SmithsCrucible),
            Self::DrawPlate => Some(ItemKind::DrawPlate),
            Self::Hammer => Some(ItemKind::JewellersHammer),
            Self::Pliers => Some(ItemKind::Pliers),
            Self::Blowpipe => Some(ItemKind::Blowpipe),
            Self::Graver => Some(ItemKind::Graver),
            Self::Burnisher => Some(ItemKind::Burnisher),
            Self::Lap => None,
        }
    }

    /// Whether its step needs heat: the Crucible a forge or a lit Jeweller's
    /// Bench, the Blowpipe any flame.
    pub fn needs_heat(self) -> bool {
        matches!(self, Self::Crucible | Self::Blowpipe)
    }

    /// The tool an item is, if any.
    pub fn of_item(item: &Item) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|tool| tool.item() == Some(item.kind))
    }

    /// Its place in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }
}
