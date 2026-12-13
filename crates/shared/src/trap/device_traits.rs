//! What each `Device` is like besides how it is set off: as an item, once
//! set off, poisoned, seen. First guesses where the owner decided nothing.

use super::{Device, Reset};

impl Device {
    /// Whether it is an item, carried and set by hand. Pits and trapdoors are
    /// dug and built (generated only), flaming traps poured.
    pub const fn is_item(self) -> bool {
        !matches!(self, Self::Pit { .. } | Self::Trapdoor | Self::Flaming(_))
    }

    /// The item's weight in grams and cells (width, height); a pit's,
    /// trapdoor's or flaming trap's are a stand-in, as they are no items.
    pub const fn grams(self) -> u32 {
        match self {
            Self::Snare => 100,
            Self::JawTrap => 3_000,
            Self::Spikes => 4_000,
            Self::Caltrops => 500,
            Self::ArrowTrap => 6_000,
            Self::Net => 2_000,
            Self::Deadfall => 8_000,
            Self::Gas => 1_500,
            Self::Alarm => 400,
            Self::Needle => 50,
            Self::Pit { .. } | Self::Trapdoor | Self::Flaming(_) => 1_000,
        }
    }

    pub const fn cells(self) -> (u8, u8) {
        match self {
            Self::JawTrap | Self::Spikes | Self::ArrowTrap | Self::Net => (2, 2),
            Self::Deadfall => (2, 3),
            _ => (1, 1),
        }
    }

    /// What it is once set off.
    pub const fn reset(self) -> Reset {
        match self {
            Self::Spikes | Self::Trapdoor | Self::Alarm => Reset::Itself,
            Self::ArrowTrap => Reset::Ammo,
            Self::Caltrops | Self::Pit { .. } => Reset::Stays,
            _ => Reset::Spent,
        }
    }

    /// Whether a poison coating can be put on it before setting
    /// (`shared::coating`).
    pub const fn coatable(self) -> bool {
        matches!(
            self,
            Self::Spikes | Self::Caltrops | Self::JawTrap | Self::Needle
        )
    }

    /// Whether it starts hidden when set: caltrops are scattered in sight.
    pub const fn starts_hidden(self) -> bool {
        !matches!(self, Self::Caltrops)
    }

    /// Whether anyone in sight sees it once set off (an open pit, sprung
    /// spikes), drawn as itself rather than as a known trap's overlay.
    pub const fn seen_once_sprung(self) -> bool {
        matches!(
            self,
            Self::Pit { .. }
                | Self::Spikes
                | Self::Snare
                | Self::JawTrap
                | Self::Net
                | Self::Deadfall
                | Self::Caltrops
        )
    }

    /// Whether those who know it is there walk over it safely.
    pub const fn passed_by_knowing(self) -> bool {
        matches!(self, Self::Snare | Self::Alarm)
    }
}
