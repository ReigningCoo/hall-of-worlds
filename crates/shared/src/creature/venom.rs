//! Which kinds' natural weapons carry venom (Bestiary plan PR 10): fixed for
//! a kind and a weapon, so a red giant ant's sting is venomous while its
//! mandibles are not. What the venom does is `coating::Venom`'s.

use super::CreatureKind;
use crate::coating::Venom;
use crate::combat::Natural;

impl CreatureKind {
    /// The venom its `natural` weapon carries, if any. Only giant ants sting
    /// (the red breed, `behaviour::Breed::sting`); spiders, scorpions and
    /// snakes come later.
    pub const fn venom(self, natural: Natural) -> Option<Venom> {
        match (self, natural) {
            (CreatureKind::GiantAnt, Natural::Sting) => Some(Venom::Formic),
            _ => None,
        }
    }
}
