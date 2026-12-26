//! Which kinds' natural weapons carry venom (Bestiary plan PR 10): fixed for
//! a kind and a weapon, so a red giant ant's sting is venomous while its
//! mandibles are not. What the venom does is `coating::Venom`'s.

use super::CreatureKind;
use crate::coating::Venom;
use crate::combat::Natural;

impl CreatureKind {
    /// The venom its `natural` weapon carries, if any: giant ants' stings (the
    /// red breed, `behaviour::Breed::sting`), spiders' bites (a drider's too,
    /// on its spider's body), scorpions' stings (a scorpion man's too), a wyvern's and
    /// giant centipedes' and vipers' bites.
    pub const fn venom(self, natural: Natural) -> Option<Venom> {
        use CreatureKind::{
            Drider, GiantAnt, GiantCentipede, GiantScorpion, GiantSpider, ScorpionMan, Viper,
            Wyvern,
        };
        match (self, natural) {
            (GiantAnt, Natural::Sting) => Some(Venom::Formic),
            (GiantSpider | Drider, Natural::Bite) => Some(Venom::Spider),
            (GiantScorpion | ScorpionMan | Wyvern, Natural::Sting) => Some(Venom::Scorpion),
            (GiantCentipede, Natural::Bite) => Some(Venom::Centipede),
            (Viper, Natural::Bite) => Some(Venom::Viper),
            _ => None,
        }
    }
}
