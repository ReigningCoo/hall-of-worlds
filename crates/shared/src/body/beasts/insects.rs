//! Insects (mob combat abilities plan PR 12): a giant ant on six jointed legs, its
//! thorax level with a round head in front (mandibles and antennae) and its gaster
//! behind as the abdomen. A worker's body: castes are reshaped from it
//! (`body/castes.rs`). A giant beetle (Bestiary plan PR 12) on the same six
//! legs, its abdomen under two hard wing cases and males with a horn, and a
//! giant centipede on seven pairs along a long, low body, with venom claws
//! (drawn as fangs) and long antennae. About a big dog's size, first guesses.

use super::super::parts::{Coat, Horns, NONE, Parts};
use super::super::taurs::Arthropod;
use super::sexes::{Sex, Sexes};
use super::{Beast, Plan};

pub(super) const GIANT_ANT: Beast = Beast {
    name: "Giant Ant",
    plan: Plan::Arthropod(Arthropod {
        height: 380,
        front: 480,
        barrel: (120, 110),
        reach: 620,
        leg: 30,
        pairs: 3,
        head: (300, 150),
    }),
    parts: Parts {
        abdomen: 620,
        mandibles: 200,
        antennae: 460,
        ..NONE
    },
    sexes: None,
};

pub(super) const GIANT_BEETLE: Beast = Beast {
    name: "Giant Beetle",
    plan: Plan::Arthropod(Arthropod {
        height: 320,
        front: 420,
        barrel: (210, 150),
        reach: 520,
        leg: 34,
        pairs: 3,
        head: (200, 150),
    }),
    parts: Parts {
        abdomen: 760,
        mandibles: 140,
        antennae: 220,
        coat_shape: Coat::WingCases,
        coat_length: 90,
        ..NONE
    },
    sexes: Some(BEETLE_SEXES),
};

/// Only males carry the horn, a rhinoceros beetle's, and stand a little
/// bigger.
const BEETLE_SEXES: Sexes = Sexes {
    male: Sex {
        horns: Horns::Beetle,
        horn_length: 420,
        size: 1060,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 960,
        ..Sex::of(NONE)
    },
};

pub(super) const GIANT_CENTIPEDE: Beast = Beast {
    name: "Giant Centipede",
    plan: Plan::Arthropod(Arthropod {
        height: 150,
        front: 1900,
        barrel: (120, 70),
        reach: 300,
        leg: 18,
        pairs: 7,
        head: (150, 110),
    }),
    parts: Parts {
        fangs: 110,
        antennae: 420,
        ..NONE
    },
    sexes: None,
};
