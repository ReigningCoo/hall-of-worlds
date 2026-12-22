//! Predators' bodies (Bestiary plan PR 7), from the research's heights and
//! lengths (`docs/context/research-creatures.md`), the middle of each range: a
//! neutral adult's, each sex's in `predators_sexes.rs`. The bear walks flat on
//! its soles with a dished face, short-tailed; the cats have a long,
//! low trunk (`wild_trunks.rs`), a broad, blunt head (`wild_heads.rs`), round ears and
//! long tails.

use super::super::parts::{Ears, Feet, NONE, Parts, Snout, Tail};
use super::wild_heads::{BEAR_HEAD, GREAT_CAT_HEAD, LYNX_HEAD};
use super::{Beast, Fourfoot, Plan, predators_sexes, wild_trunks};

/// A brown bear: a deep, heavy trunk humped over the shoulders, thick legs on
/// broad flat soles, a big round head with small round ears, a stub of a tail
/// and a thick coat.
pub(super) const BEAR: Beast = Beast {
    name: "Bear",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1150,
        body: 1050,
        barrel: (300, 380),
        fore: [120, 95, 70, 62],
        hind: [130, 100, 72, 62],
        foot: 230,
        neck: (285, 61, 145),
        head: (450, 18, &BEAR_HEAD),
        coat: 60,
        measured: &wild_trunks::BEAR,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 140,
        ears: 70,
        ear_shape: Ears::Round,
        tail: 100,
        tail_shape: Tail::Plain,
        feet: Feet::Plantigrade,
        ..NONE
    },
    sexes: Some(predators_sexes::BEAR),
};

/// A lynx: long legs and big paws for snow, a short bobbed tail, tufted
/// upright ears and a ruff at the cheeks.
pub(super) const LYNX: Beast = Beast {
    name: "Lynx",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 600,
        body: 560,
        barrel: (85, 130),
        fore: [42, 32, 24, 24],
        hind: [52, 40, 28, 25],
        foot: 120,
        neck: (210, 45, 62),
        head: (195, 5, &LYNX_HEAD),
        coat: 30,
        measured: &wild_trunks::LYNX,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 40,
        ears: 95,
        ear_shape: Ears::Upright,
        tail: 140,
        tail_shape: Tail::Plain,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(predators_sexes::LYNX),
};

/// A lion: long and deep-chested, on strong legs, its tail ending in a tuft;
/// a neutral one has no mane (a lioness's).
pub(super) const LION: Beast = Beast {
    name: "Lion",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1120,
        body: 1100,
        barrel: (210, 290),
        fore: [114, 92, 64, 54],
        hind: [116, 92, 60, 52],
        foot: 170,
        neck: (390, 45, 112),
        head: (360, 10, &GREAT_CAT_HEAD),
        coat: 15,
        measured: &wild_trunks::CAT,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 90,
        ears: 60,
        ear_shape: Ears::Round,
        tail: 900,
        tail_shape: Tail::Tufted,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(predators_sexes::LION),
};

/// A tiger: the longest and heaviest cat, a male about 1.2 m at the shoulder,
/// thick through the chest, shoulders and forelegs, with a long tail.
pub(super) const TIGER: Beast = Beast {
    name: "Tiger",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1120,
        body: 1320,
        barrel: (235, 310),
        fore: [160, 134, 100, 84],
        hind: [149, 117, 75, 64],
        foot: 225,
        neck: (368, 45, 151),
        head: (395, 10, &GREAT_CAT_HEAD),
        coat: 20,
        measured: &wild_trunks::TIGER,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 101,
        ears: 92,
        ear_shape: Ears::Round,
        tail: 1065,
        tail_shape: Tail::Cat,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(predators_sexes::TIGER),
};

/// A leopard: long, low and lithe, on short strong legs, with a long tail.
pub(super) const LEOPARD: Beast = Beast {
    name: "Leopard",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 650,
        body: 800,
        barrel: (120, 175),
        fore: [72, 58, 42, 36],
        hind: [75, 59, 40, 35],
        foot: 130,
        neck: (250, 45, 76),
        head: (250, 8, &GREAT_CAT_HEAD),
        coat: 12,
        measured: &wild_trunks::CAT,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 60,
        ears: 45,
        ear_shape: Ears::Round,
        tail: 800,
        tail_shape: Tail::Cat,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(predators_sexes::LEOPARD),
};
