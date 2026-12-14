//! Snakes' bodies (Bestiary plan PR 13), from the research's lengths and
//! girths (`docs/context/research-creatures.md`): a neutral adult's, on the
//! serpent plan (`serpent.rs`), each with the reptile's head drawn flatter
//! (`drawn_heads`). The viper short and thick with a broad, flat head; the
//! python long and heavy, its head narrower. In both the females grow bigger.

use super::super::parts::{NONE, Parts, Tail};
use super::drawn_heads::{PYTHON_HEAD, VIPER_HEAD};
use super::serpent::Serpent;
use super::sexes::{Sex, Sexes};
use super::{Beast, Plan};

/// A viper: about 1.6 m from nose to tail, thick for its length, a short tail.
pub(super) const VIPER: Beast = Beast {
    name: "Viper",
    plan: Plan::Serpent(Serpent {
        body: 1250,
        girth: (65, 55),
        neck: (70, 84, 32),
        head: (120, 4, &VIPER_HEAD),
    }),
    parts: Parts {
        tail: 220,
        tail_shape: Tail::Reptile,
        slither: true,
        ..NONE
    },
    sexes: Some(sexes(1050, 950)),
};

/// A python: about 5 m, as thick as a man's thigh, a long tail.
pub(super) const PYTHON: Beast = Beast {
    name: "Python",
    plan: Plan::Serpent(Serpent {
        body: 3900,
        girth: (125, 110),
        neck: (180, 84, 60),
        head: (190, 4, &PYTHON_HEAD),
    }),
    parts: Parts {
        tail: 650,
        tail_shape: Tail::Reptile,
        slither: true,
        ..NONE
    },
    sexes: Some(sexes(900, 1100)),
};

/// Males and females alike but for their size (thousandths).
const fn sexes(male: i32, female: i32) -> Sexes {
    Sexes {
        male: Sex {
            size: male,
            ..Sex::of(NONE)
        },
        female: Sex {
            size: female,
            ..Sex::of(NONE)
        },
    }
}
