//! Woodland game's bodies (Bestiary plan PR 6), from the research's heights
//! and lengths (`docs/context/research-creatures.md`), the middle of each
//! range: a neutral adult's, each sex's in `woodland_sexes.rs`. Each is built
//! on a kept or hunted animal's trunk and head: the deer on the reindeer's
//! build, the boar on the pig's, the fox on the wolf's, the hare on the
//! rabbit's.

use super::super::measured::{COW, DOG, HORSE};
use super::super::measured_heads::WOLF_HEAD;
use super::super::parts::{Ears, Feet, NONE, Parts, Snout, Tail};
use super::drawn_heads::{BOAR_HEAD, RABBIT_HEAD, SHEEP_HEAD};
use super::drawn_trunks::RABBIT as RABBIT_TRUNK;
use super::{Beast, Fourfoot, Plan, woodland_sexes};

/// A red deer: a reindeer's build, finer and longer in the leg, with a short
/// tail and big ears; a neutral one has no antlers (a hind's head).
pub(super) const DEER: Beast = Beast {
    name: "Deer",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1150,
        body: 950,
        barrel: (170, 240),
        fore: [58, 44, 22, 18],
        hind: [78, 58, 28, 20],
        foot: 100,
        neck: (480, 40, 75),
        head: (420, 35, &SHEEP_HEAD),
        coat: 15,
        measured: &HORSE,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 200,
        ears: 140,
        ear_shape: Ears::Upright,
        tail: 150,
        feet: Feet::Hooves,
        ..NONE
    },
    sexes: Some(woodland_sexes::DEER),
};

/// A wild boar: a pig's body, deeper in the chest and higher in front, on
/// longer legs, with a long head, small upright ears, tusks, a crest of
/// bristles along the neck and a thick bristly coat.
pub(super) const BOAR: Beast = Beast {
    name: "Boar",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 820,
        body: 950,
        barrel: (200, 330),
        fore: [62, 46, 22, 18],
        hind: [76, 56, 26, 20],
        foot: 55,
        neck: (150, 70, 150),
        head: (440, 30, &BOAR_HEAD),
        coat: 30,
        measured: &COW,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 230,
        ears: 90,
        ear_shape: Ears::Upright,
        tusks: 60,
        tail: 250,
        tail_shape: Tail::Thin,
        tail_hair: 60,
        feet: Feet::Hooves,
        mane: 90,
        ..NONE
    },
    sexes: Some(woodland_sexes::BOAR),
};

/// A red fox: the wolf's measured trunk and head at half its size, slighter
/// in the leg, with big ears and a long, bushy tail.
pub(super) const FOX: Beast = Beast {
    name: "Fox",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 380,
        body: 420,
        barrel: (60, 90),
        fore: [26, 20, 14, 14],
        hind: [34, 26, 18, 16],
        foot: 60,
        neck: (130, 60, 48),
        head: (165, 8, &WOLF_HEAD),
        coat: 20,
        measured: &DOG,
    }),
    parts: Parts {
        snout: Snout::Long,
        snout_length: 110,
        ears: 75,
        ear_shape: Ears::Upright,
        tail: 420,
        tail_shape: Tail::Bushy,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(woodland_sexes::FOX),
};

/// A hare: the rabbit's trunk and head, bigger, higher on longer legs, with
/// longer ears.
pub(super) const HARE: Beast = Beast {
    name: "Hare",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 280,
        body: 250,
        barrel: (70, 100),
        fore: [12, 9, 7, 6],
        hind: [26, 19, 11, 8],
        foot: 100,
        neck: (55, 45, 35),
        head: (120, 15, &RABBIT_HEAD),
        coat: 5,
        measured: &RABBIT_TRUNK,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 26,
        ears: 140,
        ear_shape: Ears::Long,
        tail: 60,
        tail_shape: Tail::Bushy,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(woodland_sexes::HARE),
};
