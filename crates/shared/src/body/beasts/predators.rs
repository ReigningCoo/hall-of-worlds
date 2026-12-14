//! Predators' bodies (Bestiary plan PR 7), from the research's heights and
//! lengths (`docs/context/research-creatures.md`), the middle of each range: a
//! neutral adult's, each sex's in `predators_sexes.rs`. The bear walks flat on
//! its soles with the measured dog's head, short-tailed; the cats stand on the
//! dog's trunk with a drawn cat's head (`CAT_HEAD`), round ears and long tails.

use super::super::measured::{COW, DOG};
use super::super::measured_heads::DOG_HEAD;
use super::super::parts::{Ears, Feet, NONE, Parts, Snout, Tail};
use super::drawn_heads::CAT_HEAD;
use super::{Beast, Fourfoot, Plan, predators_sexes};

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
        neck: (220, 70, 190),
        head: (420, 20, &DOG_HEAD),
        coat: 60,
        measured: &COW,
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
        neck: (150, 50, 70),
        head: (190, 5, &CAT_HEAD),
        coat: 30,
        measured: &DOG,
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
        fore: [95, 72, 48, 44],
        hind: [110, 85, 52, 44],
        foot: 170,
        neck: (280, 45, 150),
        head: (360, 10, &CAT_HEAD),
        coat: 15,
        measured: &DOG,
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

/// A tiger: the longest and heaviest cat, lower at the shoulder than a lion,
/// with a long tail and a ruff of cheek fur.
pub(super) const TIGER: Beast = Beast {
    name: "Tiger",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1000,
        body: 1200,
        barrel: (220, 290),
        fore: [100, 76, 50, 46],
        hind: [112, 86, 54, 46],
        foot: 180,
        neck: (260, 45, 150),
        head: (370, 10, &CAT_HEAD),
        coat: 20,
        measured: &DOG,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 95,
        ears: 55,
        ear_shape: Ears::Round,
        tail: 1000,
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
        fore: [62, 48, 32, 30],
        hind: [72, 55, 35, 30],
        foot: 130,
        neck: (200, 45, 95),
        head: (250, 8, &CAT_HEAD),
        coat: 12,
        measured: &DOG,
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
