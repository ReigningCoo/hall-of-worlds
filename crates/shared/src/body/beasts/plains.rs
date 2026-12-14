//! The plains' grazers and scavengers' bodies (Bestiary plan PR 8), from the
//! research's heights and lengths (`docs/context/research-creatures.md`): a
//! neutral adult's, each sex's in `plains_sexes.rs`. Each is built on a kept
//! or hunted animal's trunk and head: the bison on the cow's, the antelope
//! on the sheep's head (on the horse's slimmer trunk), the elk on the
//! reindeer's build, the dogs on the wolf's, the hyena's back sloping.

use super::super::measured::{COW, DOG, HORSE};
use super::super::measured_heads::{COW_HEAD, WOLF_HEAD};
use super::super::parts::{Coat, Ears, Feet, Horns, NONE, Parts, Snout, Tail};
use super::drawn_heads::SHEEP_HEAD;
use super::drawn_trunks::HYENA as HYENA_TRUNK;
use super::{Beast, Fourfoot, Plan, plains_sexes};

/// A bison: the cow's trunk, deeper in front, with a hump over the
/// shoulders, the head hung low, short horns, and a shaggy cape, beard and
/// fringe over the forequarters.
pub(super) const BISON: Beast = Beast {
    name: "Bison",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1650,
        body: 1350,
        barrel: (330, 450),
        fore: [115, 86, 48, 42],
        hind: [128, 100, 54, 46],
        foot: 105,
        neck: (260, 85, 190),
        head: (560, 65, &COW_HEAD),
        coat: 45,
        measured: &COW,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 300,
        ears: 80,
        ear_shape: Ears::Sideways,
        horns: Horns::Bull,
        horn_length: 260,
        tail: 500,
        tail_shape: Tail::Thin,
        tail_hair: 150,
        feet: Feet::Hooves,
        mane: 160,
        beard: 140,
        fringe: 90,
        humps: 1,
        hump: 220,
        hump_along: 1000,
        coat_shape: Coat::Skirt,
        coat_length: 120,
        ..NONE
    },
    sexes: Some(plains_sexes::BISON),
};

/// An antelope: slim and long-legged, with the sheep's head, horns swept
/// back and a short tufted tail.
pub(super) const ANTELOPE: Beast = Beast {
    name: "Antelope",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 900,
        body: 700,
        barrel: (120, 180),
        fore: [42, 32, 16, 13],
        hind: [56, 42, 20, 15],
        foot: 70,
        neck: (380, 40, 55),
        head: (300, 40, &SHEEP_HEAD),
        coat: 5,
        measured: &HORSE,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 140,
        ears: 110,
        ear_shape: Ears::Upright,
        horns: Horns::Back,
        horn_length: 300,
        tail: 200,
        tail_shape: Tail::Thin,
        tail_hair: 60,
        feet: Feet::Hooves,
        ..NONE
    },
    sexes: Some(plains_sexes::ANTELOPE),
};

/// An elk: the reindeer's build, taller and heavier, with a shaggy neck, a
/// short tail and big ears; a neutral one has no antlers (a cow's head).
pub(super) const ELK: Beast = Beast {
    name: "Elk",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 1450,
        body: 1150,
        barrel: (230, 320),
        fore: [80, 60, 32, 26],
        hind: [104, 80, 40, 30],
        foot: 120,
        neck: (520, 45, 100),
        head: (500, 35, &SHEEP_HEAD),
        coat: 25,
        measured: &HORSE,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 230,
        ears: 150,
        ear_shape: Ears::Upright,
        tail: 120,
        feet: Feet::Hooves,
        mane: 60,
        dewlap: 40,
        ..NONE
    },
    sexes: Some(plains_sexes::ELK),
};

/// A wild dog: the wolf's trunk and head, smaller and leaner, with big
/// upright ears and a bushy tail.
pub(super) const WILD_DOG: Beast = Beast {
    name: "Wild dog",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 620,
        body: 560,
        barrel: (85, 125),
        fore: [40, 30, 20, 22],
        hind: [52, 38, 28, 26],
        foot: 90,
        neck: (190, 65, 70),
        head: (230, 8, &WOLF_HEAD),
        coat: 8,
        measured: &DOG,
    }),
    parts: Parts {
        snout: Snout::Long,
        snout_length: 140,
        ears: 110,
        ear_shape: Ears::Upright,
        tail: 330,
        tail_shape: Tail::Bushy,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(plains_sexes::WILD_DOG),
};

/// A jackal: the wolf's trunk and head, fox-sized and slight, with big ears
/// and a bushy tail.
pub(super) const JACKAL: Beast = Beast {
    name: "Jackal",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 450,
        body: 440,
        barrel: (60, 90),
        fore: [28, 22, 15, 15],
        hind: [36, 28, 19, 17],
        foot: 70,
        neck: (150, 60, 52),
        head: (185, 8, &WOLF_HEAD),
        coat: 12,
        measured: &DOG,
    }),
    parts: Parts {
        snout: Snout::Long,
        snout_length: 120,
        ears: 95,
        ear_shape: Ears::Upright,
        tail: 300,
        tail_shape: Tail::Bushy,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(plains_sexes::JACKAL),
};

/// A spotted hyena: the wolf's head, broad and short-muzzled, on a trunk
/// sloping from high shoulders to a low rump, with round ears, a short mane
/// and a short bushy tail.
pub(super) const HYENA: Beast = Beast {
    name: "Hyena",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 800,
        body: 700,
        barrel: (130, 190),
        fore: [62, 48, 30, 30],
        hind: [60, 44, 28, 26],
        foot: 100,
        neck: (250, 55, 105),
        head: (300, 12, &WOLF_HEAD),
        coat: 12,
        measured: &HYENA_TRUNK,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 130,
        ears: 80,
        ear_shape: Ears::Round,
        tail: 280,
        tail_shape: Tail::Bushy,
        feet: Feet::Digitigrade,
        mane: 50,
        ..NONE
    },
    sexes: Some(plains_sexes::HYENA),
};
