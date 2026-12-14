//! How predators' males and females differ (Bestiary plan PR 7), from the
//! research's dimorphism notes: lions maned, every male bigger, a bear boar
//! much the biggest.

use super::super::parts::NONE;
use super::sexes::{Sex, Sexes};

/// Brown bears: boars far bigger than sows.
pub(super) const BEAR: Sexes = Sexes {
    male: Sex {
        size: 1100,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 900,
        ..Sex::of(NONE)
    },
};

/// Lynx: males a little bigger.
pub(super) const LYNX: Sexes = Sexes {
    male: Sex {
        size: 1040,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 960,
        ..Sex::of(NONE)
    },
};

/// Lions: males bigger, with a heavy mane over the neck and shoulders;
/// lionesses maneless.
pub(super) const LION: Sexes = Sexes {
    male: Sex {
        mane: 450,
        size: 1070,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 930,
        ..Sex::of(NONE)
    },
};

/// Tigers: males bigger.
pub(super) const TIGER: Sexes = Sexes {
    male: Sex {
        size: 1070,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 930,
        ..Sex::of(NONE)
    },
};

/// Leopards: males bigger.
pub(super) const LEOPARD: Sexes = Sexes {
    male: Sex {
        size: 1060,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 940,
        ..Sex::of(NONE)
    },
};
