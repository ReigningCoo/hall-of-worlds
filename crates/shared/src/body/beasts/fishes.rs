//! Fish, eels and sharks' bodies (Bestiary plan PR 20), on the fish plan
//! (`fish.rs`): a neutral adult's, each with the fish head drawn by hand
//! (`FISH_HEAD`) at its own length. The fish of a shoal deep and short, the
//! eel long and slim as a snake, the shark long, heavy and round. Fins and the
//! swimming wave come with `Parts::fins` and `Parts::slither`; the tail fin is
//! drawn by the fins, so `tail` is 0.

use super::super::parts::{NONE, Parts};
use super::fish::{FISH_HEAD, Fish};
use super::sexes::{Sex, Sexes};
use super::{Beast, Plan};

/// What every one of them has: fins, and a trunk swimming in a wave.
const FINNED: Parts = Parts {
    fins: true,
    slither: true,
    tail: 0,
    ..NONE
};

/// A fish of a shoal: about half a metre, deep and flat-sided.
pub(super) const FISH: Beast = Beast {
    name: "Fish",
    plan: Plan::Fish(Fish {
        body: 380,
        girth: (40, 85),
        hover: 60,
        head: (110, 0, &FISH_HEAD),
    }),
    parts: FINNED,
    sexes: None,
};

/// An eel: about 1.5 m, as slim and round as a snake.
pub(super) const EEL: Beast = Beast {
    name: "Eel",
    plan: Plan::Fish(Fish {
        body: 1300,
        girth: (42, 50),
        hover: 40,
        head: (120, 0, &FISH_HEAD),
    }),
    parts: FINNED,
    sexes: Some(sexes(900, 1100)),
};

/// A shark: about 3 m, heavy and round, its head long.
pub(super) const SHARK: Beast = Beast {
    name: "Shark",
    plan: Plan::Fish(Fish {
        body: 2300,
        girth: (230, 290),
        hover: 150,
        head: (600, 0, &FISH_HEAD),
    }),
    parts: FINNED,
    sexes: Some(sexes(920, 1080)),
};

/// Males and females alike but for their size (thousandths): the females
/// bigger.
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
