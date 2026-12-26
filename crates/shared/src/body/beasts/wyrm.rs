//! A wyrm's body (dragons plan): a serpent's (`serpent.rs`) as thick as a drake's trunk
//! and near 10 m long, with a drake's head held up on its neck, horns and crest.

use super::super::parts::{Horns, NONE, Parts, Tail};
use super::drawn_heads::DRAKE_HEAD;
use super::serpent::Serpent;
use super::sexes::{Sex, Sexes};
use super::{Beast, Plan};

pub(super) const WYRM: Beast = Beast {
    name: "Wyrm",
    plan: Plan::Serpent(Serpent {
        body: 5600,
        girth: (380, 330),
        neck: (1000, 62, 205),
        head: (820, 12, &DRAKE_HEAD),
    }),
    parts: PARTS,
    sexes: Some(SEXES),
};

const PARTS: Parts = Parts {
    tail: 2300,
    tail_shape: Tail::Reptile,
    horns: Horns::Dragon,
    horn_length: 460,
    crest: 170,
    slither: true,
    ..NONE
};

/// As drakes'.
const SEXES: Sexes = Sexes {
    male: Sex {
        horn_length: 540,
        size: 960,
        ..Sex::of(PARTS)
    },
    female: Sex {
        horn_length: 390,
        size: 1060,
        ..Sex::of(PARTS)
    },
};
