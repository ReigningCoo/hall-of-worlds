//! `Head`: the heads arrows and bolts are made with (research's ammunition
//! table). What each does against flesh and armour is the shooting rules'
//! (ranged weapons plan PR 4).

use serde::{Deserialize, Serialize};

use super::Ammo;

/// An arrow's or bolt's head.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Head {
    /// A narrow point: through mail and padding, bending on plate.
    Bodkin,
    /// Two to four wide blades: wide wounds, little against armour.
    Broadhead,
    /// Swallowtailed: hard to pull out.
    Barbed,
    /// Three-bladed, Scythian.
    Trilobate,
    /// A blunt knob for small game, easily found again.
    Blunt,
    /// Tow and pitch bound behind the head: setting alight, little harm.
    Fire,
    /// Whistles in flight: alarms and signals.
    Whistling,
    /// Heavy fletching that stops it within about 30 m: for birds.
    FluFlu,
}

impl Head {
    /// The heads each may have, by weight as rolled: arrows every one, bolts
    /// the square bodkins most, broadheads, blunts and fire bolts.
    pub fn of(ammo: Ammo) -> &'static [(Self, u64)] {
        match ammo {
            Ammo::Arrow => &[
                (Self::Bodkin, 4),
                (Self::Broadhead, 4),
                (Self::Barbed, 2),
                (Self::Trilobate, 1),
                (Self::Blunt, 2),
                (Self::Fire, 1),
                (Self::Whistling, 1),
                (Self::FluFlu, 1),
            ],
            Ammo::Bolt => &[
                (Self::Bodkin, 5),
                (Self::Broadhead, 2),
                (Self::Blunt, 1),
                (Self::Fire, 1),
            ],
            _ => &[],
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Bodkin => "Bodkin",
            Self::Broadhead => "Broadhead",
            Self::Barbed => "Barbed",
            Self::Trilobate => "Trilobate",
            Self::Blunt => "Blunt",
            Self::Fire => "Fire",
            Self::Whistling => "Whistling",
            Self::FluFlu => "Flu-flu",
        }
    }

    /// Grams it adds to its arrow or bolt: the tow and pitch of a fire head,
    /// the heavy fletching of a flu-flu.
    pub const fn extra_grams(self) -> u32 {
        match self {
            Self::Fire => 15,
            Self::FluFlu | Self::Whistling => 5,
            _ => 0,
        }
    }
}
