//! How traps are set off: `Trigger`, every device's built-in way, and
//! `TriggerItem`, the triggers that are items of their own.

use serde::{Deserialize, Serialize};

/// How a trap or trigger is set off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trigger {
    /// A creature's centre entering its cell, if heavy enough
    /// (`Device::least_grams`); Levitate passes over.
    Step,
    /// A creature crossing a line (a tripwire, an alarm's string).
    Line,
    /// Opening or unlocking the door or chest it is on.
    Open,
    /// Fire reaching it (an arrow, a spell): flaming traps.
    Fire,
}

/// A trigger that is an item of its own, setting off the traps it is linked
/// to (a tripwire opening a pit behind the player) and nothing itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriggerItem {
    Tripwire,
    PressurePlate,
}

impl TriggerItem {
    pub const ALL: [Self; 2] = [Self::Tripwire, Self::PressurePlate];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Tripwire => "Tripwire",
            Self::PressurePlate => "Pressure Plate",
        }
    }

    pub const fn trigger(self) -> Trigger {
        match self {
            Self::Tripwire => Trigger::Line,
            Self::PressurePlate => Trigger::Step,
        }
    }

    /// The least a creature must weigh to set it off, in grams: a wire is
    /// caught by anything walking, a plate wants some weight.
    pub const fn least_grams(self) -> u32 {
        match self {
            Self::Tripwire => 1_000,
            Self::PressurePlate => 10_000,
        }
    }

    /// The item's weight and cells (width, height): first guesses.
    pub const fn grams(self) -> u32 {
        match self {
            Self::Tripwire => 100,
            Self::PressurePlate => 2_500,
        }
    }

    pub const fn cells(self) -> (u8, u8) {
        match self {
            Self::Tripwire => (1, 1),
            Self::PressurePlate => (2, 2),
        }
    }
}
