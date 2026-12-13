//! `TrapPiece`: what one trap item is, a device or a trigger of its own, and
//! which kind of item each is.

use serde::{Deserialize, Serialize};

use super::{Device, TriggerItem};
use crate::item::ItemKind;

/// A trap item's device (`ItemKind::Trap`) or trigger (`ItemKind::TrapTrigger`),
/// and what a set trap is. Give Item's option for both kinds (`Field::Trap`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrapPiece {
    Device(Device),
    Trigger(TriggerItem),
}

impl TrapPiece {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Device(device) => device.name(),
            Self::Trigger(trigger) => trigger.name(),
        }
    }

    /// The kind of item it is.
    pub const fn kind(self) -> ItemKind {
        match self {
            Self::Device(_) => ItemKind::Trap,
            Self::Trigger(_) => ItemKind::TrapTrigger,
        }
    }

    /// Whether it can be an item: every trigger, and devices set by hand.
    pub const fn is_item(self) -> bool {
        match self {
            Self::Device(device) => device.is_item(),
            Self::Trigger(_) => true,
        }
    }

    pub const fn grams(self) -> u32 {
        match self {
            Self::Device(device) => device.grams(),
            Self::Trigger(trigger) => trigger.grams(),
        }
    }

    pub const fn cells(self) -> (u8, u8) {
        match self {
            Self::Device(device) => device.cells(),
            Self::Trigger(trigger) => trigger.cells(),
        }
    }

    /// Every piece a kind of item can be, in order: none for other kinds.
    pub fn of_kind(kind: ItemKind) -> Vec<Self> {
        match kind {
            ItemKind::Trap => (Device::ALL.into_iter())
                .filter(|device| device.is_item())
                .map(Self::Device)
                .collect(),
            ItemKind::TrapTrigger => TriggerItem::ALL.into_iter().map(Self::Trigger).collect(),
            _ => Vec::new(),
        }
    }
}
