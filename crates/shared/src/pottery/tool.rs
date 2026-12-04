//! The five pottery tools, each with its own sub-skill (glass and pottery
//! plan, owner 2026-12-01). Three are items, carried or put on a Potter's
//! Wheel (`crafting_bench::POTTERS_WHEEL_TOOLS`); the wheel is the Potter's
//! Wheel's own and the firing the Kiln's, not items.

use serde::{Deserialize, Serialize};

use super::skills::{FIRING, GLAZING, THROWING, TURNING, WEDGING};
use crate::crafting_bench::Craft;
use crate::item::{Item, ItemKind};

/// One pottery tool, in the order a forming's steps go (`Forming`); a
/// firing's are the Kiln, the Glaze Mop and the Kiln again (`Firing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tool {
    /// The Wedging Wire: the clay cut, slammed and tempered.
    WedgingWire,
    /// The Potter's Wheel's own wheel: the pot thrown.
    Wheel,
    /// The Turning Tool: a foot trimmed, a handle pulled, slip or sgraffito.
    TurningTool,
    /// The Glaze Mop: the glaze laid on.
    GlazeMop,
    /// The Kiln's own firing: drying and bisque, or the glaze firing.
    Kiln,
    // New tools go at the end: messages carry one by its place in this list.
}

impl Tool {
    pub const ALL: [Self; 5] = [
        Self::WedgingWire,
        Self::Wheel,
        Self::TurningTool,
        Self::GlazeMop,
        Self::Kiln,
    ];

    /// "Wedging Wire", "Wheel", "Turning Tool", "Glaze Mop", "Kiln".
    pub fn name(self) -> &'static str {
        match self {
            Self::WedgingWire => "Wedging Wire",
            Self::Wheel => "Wheel",
            Self::TurningTool => "Turning Tool",
            Self::GlazeMop => "Glaze Mop",
            Self::Kiln => "Kiln",
        }
    }

    /// Its sub-skill's path in the skill tree, under Pottery.
    pub fn sub_skill(self) -> &'static str {
        match self {
            Self::WedgingWire => WEDGING,
            Self::Wheel => THROWING,
            Self::TurningTool => TURNING,
            Self::GlazeMop => GLAZING,
            Self::Kiln => FIRING,
        }
    }

    /// The kind of item it is, or `None` for a bench's own (the wheel, the
    /// kiln).
    pub fn item(self) -> Option<ItemKind> {
        match self {
            Self::WedgingWire => Some(ItemKind::WedgingWire),
            Self::TurningTool => Some(ItemKind::TurningTool),
            Self::GlazeMop => Some(ItemKind::GlazeMop),
            Self::Wheel | Self::Kiln => None,
        }
    }

    /// The bench whose own it is: the Potter's Wheel's wheel, the Kiln's
    /// firing; `None` for the carried tools.
    pub fn bench(self) -> Option<Craft> {
        match self {
            Self::Wheel => Some(Craft::PottersWheel),
            Self::Kiln => Some(Craft::Kiln),
            _ => None,
        }
    }

    /// Whether it is a forming's (wedging, throwing, turning) rather than a
    /// firing's.
    pub fn forms(self) -> bool {
        matches!(self, Self::WedgingWire | Self::Wheel | Self::TurningTool)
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
