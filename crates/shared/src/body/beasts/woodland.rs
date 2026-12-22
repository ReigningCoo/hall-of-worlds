//! Woodland game's bodies (Bestiary plan PR 6), from the research's heights
//! and lengths (`docs/context/research-creatures.md`), the middle of each
//! range: a neutral adult's, each sex's in `woodland_sexes.rs`. Their
//! trunks are drawn in `game_trunks.rs` and `wild_trunks.rs`, and the deer's and the
//! hare's heads in `wild_heads.rs`; the fox has the wolf's trunk and head.

use super::super::measured_heads::WOLF_HEAD;
use super::super::parts::{Ears, Feet, NONE, Parts, Snout, Tail};
use super::drawn_heads::BOAR_HEAD;
use super::wild_heads::{DEER_HEAD, HARE_HEAD};
use super::{Beast, Fourfoot, Plan, game_trunks, wild_trunks, woodland_sexes};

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
        neck: (565, 33, 75),
        head: (420, 35, &DEER_HEAD),
        coat: 15,
        measured: &game_trunks::DEER,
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
        body: 800,
        barrel: (200, 330),
        fore: [62, 46, 22, 18],
        hind: [76, 56, 26, 20],
        foot: 55,
        neck: (166, 58, 150),
        head: (440, 30, &BOAR_HEAD),
        coat: 30,
        measured: &game_trunks::BOAR,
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

/// A red fox: the wolf's trunk and head at half its size, slighter
/// in the leg, with big ears and a long, bushy tail.
pub(super) const FOX: Beast = Beast {
    name: "Fox",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 380,
        body: 420,
        barrel: (60, 90),
        fore: [30, 24, 17, 15],
        hind: [34, 26, 18, 16],
        foot: 60,
        neck: (170, 45, 54),
        head: (165, 8, &WOLF_HEAD),
        coat: 20,
        measured: &wild_trunks::WOLF,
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

/// A hare: bigger and leaner than a rabbit, higher on longer legs, with longer
/// ears.
pub(super) const HARE: Beast = Beast {
    name: "Hare",
    plan: Plan::Fourfoot(Fourfoot {
        withers: 280,
        body: 250,
        barrel: (70, 100),
        fore: [15, 11, 8, 7],
        hind: [32, 24, 12, 9],
        foot: 100,
        neck: (100, 45, 35),
        head: (120, 15, &HARE_HEAD),
        coat: 5,
        measured: &wild_trunks::HARE,
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 26,
        ears: 150,
        ear_shape: Ears::Long,
        tail: 60,
        tail_shape: Tail::Bushy,
        feet: Feet::Digitigrade,
        ..NONE
    },
    sexes: Some(woodland_sexes::HARE),
};
