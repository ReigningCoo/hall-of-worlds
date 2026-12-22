//! The plains' grazers and scavengers' bodies (Bestiary plan PR 8), from the
//! research's heights and lengths (`docs/context/research-creatures.md`): a
//! neutral adult's, each sex's in `plains_sexes.rs`. Their trunks are drawn in
//! `game_trunks.rs` and `wild_trunks.rs` and their heads in `wild_heads.rs`; the dogs
//! have the wolf's head.

use super::super::measured_heads::WOLF_HEAD;
use super::super::parts::{Coat, Ears, Feet, Horns, NONE, Parts, Snout, Tail};
use super::wild_heads::{BISON_HEAD, DEER_HEAD, HYENA_HEAD};
use super::{Beast, Fourfoot, Plan, game_trunks, plains_sexes, wild_trunks};

/// A bison: low behind and deep in front, with a hump over the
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
        neck: (340, 85, 190),
        head: (600, 62, &BISON_HEAD),
        coat: 45,
        measured: &game_trunks::BISON,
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
        beard: 140,
        fringe: 90,
        humps: 1,
        hump: 220,
        hump_along: 1000,
        coat_shape: Coat::Ruff,
        coat_length: 170,
        ..NONE
    },
    sexes: Some(plains_sexes::BISON),
};

/// An antelope: slim and long-legged, with horns swept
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
        neck: (460, 30, 55),
        head: (300, 40, &DEER_HEAD),
        coat: 5,
        measured: &game_trunks::ANTELOPE,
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
        neck: (600, 45, 100),
        head: (500, 35, &DEER_HEAD),
        coat: 25,
        measured: &game_trunks::ELK,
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
        neck: (255, 45, 70),
        head: (230, 8, &WOLF_HEAD),
        coat: 8,
        measured: &wild_trunks::WILD_DOG,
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
        neck: (197, 45, 52),
        head: (185, 8, &WOLF_HEAD),
        coat: 12,
        measured: &wild_trunks::WILD_DOG,
    }),
    parts: Parts {
        snout: Snout::Long,
        snout_length: 120,
        ears: 105,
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
        neck: (310, 45, 105),
        head: (300, 12, &HYENA_HEAD),
        coat: 12,
        measured: &wild_trunks::HYENA,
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
