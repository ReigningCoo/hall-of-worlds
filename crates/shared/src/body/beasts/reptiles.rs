//! Reptiles' bodies (Bestiary plan PR 9), from the research's lengths and
//! weights (`docs/context/research-creatures.md`): a neutral adult's, each
//! sex's in `reptiles_sexes.rs`. All three sprawl (`Parts::sprawl`) on a drawn
//! low, flat trunk (`drawn_trunks::REPTILE`) with the reptile's head drawn out
//! (`drawn_heads`): the crocodile long-jawed with a heavy tail, the monitor
//! slimmer, the tortoise under a domed shell (`Coat::Shell`).

use super::super::parts::{Coat, Feet, NONE, Parts, Tail};
use super::drawn_heads::{CROCODILE_HEAD, LIZARD_HEAD, TORTOISE_HEAD};
use super::drawn_trunks::REPTILE;
use super::{Beast, Fourfoot, Plan, reptiles_sexes};

/// A crocodile: a long, low, armoured trunk on short sprawled legs, a long
/// flat head and a tail as long again as the body, thick at its root.
pub(super) const CROCODILE: Beast = Beast {
    name: "Crocodile",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 420,
        body: 1100,
        barrel: (300, 160),
        fore: [70, 55, 40, 34],
        hind: [90, 65, 45, 38],
        foot: 180,
        neck: (250, 80, 150),
        head: (620, 0, &CROCODILE_HEAD),
        coat: 10,
        measured: &REPTILE,
    }),
    parts: Parts {
        tail: 1800,
        tail_shape: Tail::Reptile,
        feet: Feet::Digitigrade,
        sprawl: true,
        ..NONE
    },
    sexes: Some(reptiles_sexes::CROCODILE),
};

/// A giant lizard (a monitor): slimmer and higher-stepping than a crocodile,
/// on a long neck, its tail half its length.
pub(super) const GIANT_LIZARD: Beast = Beast {
    name: "Giant Lizard",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 340,
        body: 650,
        barrel: (150, 100),
        fore: [42, 34, 26, 22],
        hind: [52, 40, 30, 24],
        foot: 110,
        neck: (220, 70, 70),
        head: (270, 5, &LIZARD_HEAD),
        coat: 0,
        measured: &REPTILE,
    }),
    parts: Parts {
        tail: 1250,
        tail_shape: Tail::Reptile,
        feet: Feet::Digitigrade,
        sprawl: true,
        ..NONE
    },
    sexes: Some(reptiles_sexes::GIANT_LIZARD),
};

/// A giant tortoise: a broad, short trunk under a high domed shell, thick
/// pillar legs on flat soles, a wrinkled neck and a stub of a tail.
pub(super) const TORTOISE: Beast = Beast {
    name: "Tortoise",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 460,
        body: 650,
        barrel: (320, 180),
        fore: [72, 66, 62, 62],
        hind: [80, 72, 66, 64],
        foot: 130,
        neck: (240, 55, 60),
        head: (170, 10, &TORTOISE_HEAD),
        coat: 0,
        measured: &REPTILE,
    }),
    parts: Parts {
        tail: 120,
        tail_shape: Tail::Plain,
        feet: Feet::Plantigrade,
        sprawl: true,
        coat_shape: Coat::Shell,
        coat_length: 150,
        ..NONE
    },
    sexes: Some(reptiles_sexes::TORTOISE),
};
