//! How the plains' grazers' and scavengers' males and females differ
//! (Bestiary plan PR 8), from the research's dimorphism notes: bison bulls
//! far heavier with bigger humps, antelope bucks longer-horned, elk bulls
//! antlered, hyena females the bigger.

use super::super::parts::{Horns, NONE};
use super::sexes::{Sex, Sexes};

/// Bison: bulls far bigger, with a taller hump, thicker horns and a heavier
/// cape; cows lighter, with an udder.
pub(super) const BISON: Sexes = Sexes {
    male: Sex {
        horns: Horns::Bull,
        horn_length: 320,
        hump: 280,
        beard: 180,
        size: 1100,
        ..Sex::of(NONE)
    },
    female: Sex {
        horns: Horns::Bull,
        horn_length: 220,
        hump: 160,
        beard: 90,
        udder: 60,
        size: 880,
        ..Sex::of(NONE)
    },
};

/// Antelope: bucks with long swept horns, does with short ones.
pub(super) const ANTELOPE: Sexes = Sexes {
    male: Sex {
        horns: Horns::Back,
        horn_length: 380,
        size: 1050,
        ..Sex::of(NONE)
    },
    female: Sex {
        horns: Horns::Back,
        horn_length: 160,
        udder: 20,
        size: 950,
        ..Sex::of(NONE)
    },
};

/// Elk: only bulls grow antlers, wide and branching, with a heavier neck
/// mane; cows smaller, with an udder.
pub(super) const ELK: Sexes = Sexes {
    male: Sex {
        antlers: 1000,
        tines: 6,
        mane: 240,
        neck: 150,
        size: 1080,
        ..Sex::of(NONE)
    },
    female: Sex {
        udder: 35,
        size: 920,
        ..Sex::of(NONE)
    },
};

/// Wild dogs: dogs a little bigger.
pub(super) const WILD_DOG: Sexes = Sexes {
    male: Sex {
        size: 1040,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 960,
        ..Sex::of(NONE)
    },
};

/// Jackals: much alike.
pub(super) const JACKAL: Sexes = Sexes {
    male: Sex {
        size: 1020,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 980,
        ..Sex::of(NONE)
    },
};

/// Spotted hyenas: the females bigger and heavier than the males.
pub(super) const HYENA: Sexes = Sexes {
    male: Sex {
        size: 950,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 1050,
        ..Sex::of(NONE)
    },
};
