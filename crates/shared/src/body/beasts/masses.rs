//! Oozes' and slimes' bodies (Bestiary plan PR 14), on the jelly plans
//! (`mass.rs`): an ooze a tall column about as high as a person's chest, a
//! slime a puddle about a metre across and a hand high. Neither has sexes.

use super::super::parts::{Jelly, NONE};
use super::mass::Mass;
use super::{Beast, Plan};

/// An ooze: about 1.4 m tall, 1.1 m across at its foot.
pub(super) const OOZE: Beast = Beast {
    name: "Ooze",
    plan: Plan::Ooze(Mass {
        height: 1400,
        base: 550,
    }),
    parts: super::super::Parts {
        jelly: Jelly::Column,
        ..NONE
    },
    sexes: None,
};

/// A slime: about a metre across and 15 cm high in the middle.
pub(super) const SLIME: Beast = Beast {
    name: "Slime",
    plan: Plan::Puddle(Mass {
        height: 150,
        base: 500,
    }),
    parts: super::super::Parts {
        jelly: Jelly::Puddle,
        ..NONE
    },
    sexes: None,
};
