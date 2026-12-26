//! Dragons' bodies (dragons plan), from the research's lengths and weights
//! (`docs/context/research-creatures.md`, "Dragon"): sprawling reptiles' legs held half
//! upright (`Parts::raised`) under a deep trunk of their own (`drawn_trunks::DRAGON`),
//! a long neck, a horned head, a crest of spines (`Parts::crest`) and a long tail. A
//! dragon's has a form (`dragon_forms.rs`). A wyvern's forelegs are its wings (`walked.rs`).

use super::super::parts::{Feet, Horns, NONE, Parts, Tail, Wings};
use super::drawn_heads::DRAKE_HEAD;
use super::drawn_trunks::{self, DRAGON};
use super::sexes::{Sex, Sexes};
use super::{Beast, Fourfoot, Plan};

/// A drake: heavy in the chest and shoulders, its neck held up and forwards, its tail
/// near half its length.
pub(super) const DRAKE: Beast = Beast {
    name: "Drake",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1200,
        body: 1180,
        barrel: (330, 370),
        fore: [155, 125, 92, 76],
        hind: [185, 142, 96, 78],
        foot: 300,
        neck: (840, 44, 150),
        head: (680, 14, &DRAKE_HEAD),
        coat: 0,
        measured: &DRAGON,
    }),
    parts: PARTS,
    sexes: Some(SEXES),
};

const PARTS: Parts = Parts {
    tail: 2050,
    tail_shape: Tail::Reptile,
    feet: Feet::Digitigrade,
    sprawl: true,
    raised: true,
    horns: Horns::Dragon,
    horn_length: 520,
    crest: 150,
    ..NONE
};

/// Females grow bigger, as many reptiles' do; males have the longer horns.
const SEXES: Sexes = Sexes {
    male: Sex {
        horn_length: 600,
        size: 960,
        ..Sex::of(PARTS)
    },
    female: Sex {
        horn_length: 430,
        size: 1060,
        ..Sex::of(PARTS)
    },
};

/// A wyvern: light behind and deep in the chest, on two legs and its folded wings, with a
/// long neck and a long, thin tail to its barb.
pub(super) const WYVERN: Beast = Beast {
    name: "Wyvern",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1450,
        body: 1250,
        barrel: (300, 380),
        fore: [160, 112, 78, 58],
        hind: [190, 140, 88, 72],
        foot: 340,
        neck: (1080, 38, 152),
        head: (700, 14, &DRAKE_HEAD),
        coat: 0,
        measured: &drawn_trunks::WYVERN,
    }),
    parts: WYVERN_PARTS,
    sexes: Some(WYVERN_SEXES),
};

const WYVERN_PARTS: Parts = Parts {
    tail: 2700,
    barb: 430,
    horn_length: 420,
    crest: 110,
    wings: Wings::Walked,
    wing: 4000,
    ..PARTS
};

/// As drakes'.
const WYVERN_SEXES: Sexes = Sexes {
    male: Sex {
        horn_length: 490,
        size: 960,
        ..Sex::of(WYVERN_PARTS)
    },
    female: Sex {
        horn_length: 350,
        size: 1060,
        ..Sex::of(WYVERN_PARTS)
    },
};
