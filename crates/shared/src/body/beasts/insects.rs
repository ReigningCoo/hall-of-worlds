//! Insects (mob combat abilities plan PR 12): a giant ant on six jointed legs, its
//! thorax level with a round head in front (mandibles and antennae) and its gaster
//! behind as the abdomen. A worker's body: castes are reshaped from it
//! (`body/castes.rs`). About a big dog's size, first guesses.

use super::super::parts::{NONE, Parts};
use super::super::taurs::Arthropod;
use super::{Beast, Plan};

pub(super) const GIANT_ANT: Beast = Beast {
    name: "Giant Ant",
    plan: Plan::Arthropod(Arthropod {
        height: 380,
        front: 480,
        barrel: (120, 110),
        reach: 620,
        leg: 30,
        pairs: 3,
        head: (300, 150),
    }),
    parts: Parts {
        abdomen: 620,
        mandibles: 200,
        antennae: 460,
        ..NONE
    },
    sexes: None,
};
