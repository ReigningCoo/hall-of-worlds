//! How woodland game's males and females differ (Bestiary plan PR 6), from
//! the research's dimorphism notes: stags antlered with a neck mane, boars
//! tusked, dog foxes and jack hares much as their mates.

use super::super::parts::NONE;
use super::sexes::{Sex, Sexes};

/// Red deer (stags about 1.2 m at the shoulder, hinds 1.05): only stags grow
/// antlers, branching, with a shaggy neck; hinds smaller, with an udder.
pub(super) const DEER: Sexes = Sexes {
    male: Sex {
        antlers: 780,
        tines: 5,
        mane: 210,
        neck: 250,
        size: 1080,
        ..Sex::of(NONE)
    },
    female: Sex {
        udder: 30,
        size: 920,
        ..Sex::of(NONE)
    },
};

/// Wild boar: boars bigger, their tusks long and curving out of the mouth,
/// their crest heavier; sows with short tusks and teats.
pub(super) const BOAR: Sexes = Sexes {
    male: Sex {
        tusks: 120,
        mane: 30,
        size: 1080,
        ..Sex::of(NONE)
    },
    female: Sex {
        tusks: 25,
        udder: 40,
        size: 920,
        ..Sex::of(NONE)
    },
};

/// Foxes: dog foxes a little bigger.
pub(super) const FOX: Sexes = Sexes {
    male: Sex {
        size: 1040,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 960,
        ..Sex::of(NONE)
    },
};

/// Hares: does a little bigger than jacks.
pub(super) const HARE: Sexes = Sexes {
    male: Sex {
        size: 970,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 1030,
        ..Sex::of(NONE)
    },
};
