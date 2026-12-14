//! How reptiles' males and females differ (Bestiary plan PR 9), from the
//! research's dimorphism notes: in all three the males grow bigger.

use super::super::parts::NONE;
use super::sexes::{Sex, Sexes};

/// Crocodiles: males far longer and heavier.
pub(super) const CROCODILE: Sexes = Sexes {
    male: Sex {
        size: 1150,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 850,
        ..Sex::of(NONE)
    },
};

/// Monitors: males bigger.
pub(super) const GIANT_LIZARD: Sexes = Sexes {
    male: Sex {
        size: 1100,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 900,
        ..Sex::of(NONE)
    },
};

/// Giant tortoises: males bigger, with longer tails.
pub(super) const TORTOISE: Sexes = Sexes {
    male: Sex {
        size: 1080,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 920,
        ..Sex::of(NONE)
    },
};
