//! Giant arachnids (Bestiary plan PR 11): a giant spider and a giant scorpion,
//! each on four pairs of jointed legs with no person on top, a small head in
//! front of the body (as an ant's) and an abdomen behind. The spider's is
//! round and high, with fangs under its head; the scorpion's is long and low,
//! with pincers on jointed arms and a tail curling up over its back to a sting.
//! About a big dog's size, first guesses.

use super::super::parts::{NONE, Parts};
use super::super::taurs::Arthropod;
use super::{Beast, Plan};

pub(super) const GIANT_SPIDER: Beast = Beast {
    name: "Giant Spider",
    plan: Plan::Arthropod(Arthropod {
        height: 420,
        front: 460,
        barrel: (180, 140),
        reach: 900,
        leg: 30,
        pairs: 4,
        head: (220, 130),
    }),
    parts: Parts {
        abdomen: 760,
        fangs: 170,
        ..NONE
    },
    sexes: None,
};

pub(super) const GIANT_SCORPION: Beast = Beast {
    name: "Giant Scorpion",
    plan: Plan::Arthropod(Arthropod {
        height: 260,
        front: 560,
        barrel: (190, 110),
        reach: 560,
        leg: 26,
        pairs: 4,
        head: (180, 140),
    }),
    parts: Parts {
        abdomen: 640,
        tail: 1000,
        sting: true,
        pincers: 620,
        ..NONE
    },
    sexes: None,
};
