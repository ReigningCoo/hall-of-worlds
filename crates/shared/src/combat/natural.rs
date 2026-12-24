//! Natural weapons (weapon damage and armour plan PR 6, owner 2026-11-29): what a
//! creature fights with when nothing is in its hands, each with its own split
//! (claws cut, bites and horns stab, hooves and fists blunt) and how hard it
//! strikes against a fist. Which kinds have which is `creature`'s
//! (`CreatureKind::natural_weapons`, `kick_with`). First guesses, to balance by
//! playing.

use serde::{Deserialize, Serialize};

use super::{Split, Weapon};
use crate::coating::Coating;
use crate::creature::CreatureKind;

/// One way of striking with the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Natural {
    /// A punch: bare hands, all blunt.
    Fist,
    /// A kick with a foot or a paw.
    Foot,
    Claws,
    /// Teeth or fangs.
    Bite,
    Horns,
    Antlers,
    /// A ram's or a goat's head brought down: blunt.
    Butt,
    Tusks,
    Hooves,
    Beak,
    /// A bird's spurs or talons.
    Spurs,
    /// A swan's wings beaten at whoever comes too near: blunt, by the hard
    /// bend of the wing.
    Wings,
    /// A scorpion's sting.
    Sting,
    /// A constrictor's coils thrown round its prey and squeezing: blunt, and
    /// holding it (`CreatureKind::constricts`, Bestiary plan PR 13).
    Coils,
    /// An ooze's or a slime's touch: blunt, its acid wearing whatever it
    /// meets by the kind's own table (`durability::acid`, Bestiary plan PR 14).
    Acid,
}

impl Natural {
    /// How its blows cut, stab or strike blunt.
    pub const fn split(self) -> Split {
        match self {
            Natural::Fist
            | Natural::Foot
            | Natural::Butt
            | Natural::Hooves
            | Natural::Coils
            | Natural::Wings
            | Natural::Acid => Split::BLUNT,
            Natural::Claws => Split::new(800, 150, 50),
            Natural::Bite => Split::new(300, 600, 100),
            Natural::Horns => Split::new(0, 700, 300),
            Natural::Antlers => Split::new(0, 500, 500),
            Natural::Tusks => Split::new(500, 400, 100),
            Natural::Beak => Split::new(0, 700, 300),
            Natural::Spurs => Split::new(450, 550, 0),
            Natural::Sting => Split::new(0, 1000, 0),
        }
    }

    /// How hard it is, steel 100 (durability plan PR 3): what it wears armour
    /// and shields by. Fists and feet are flesh; claws, horns, hooves and
    /// beaks horn; teeth a little harder.
    pub const fn hardness(self) -> u16 {
        match self {
            Natural::Fist | Natural::Foot | Natural::Butt | Natural::Coils | Natural::Acid => {
                crate::durability::SOFT
            }
            Natural::Bite | Natural::Tusks => 40,
            _ => 35,
        }
    }

    /// How hard it strikes, per mille of a fist with the same strength: teeth,
    /// horns and hooves are what such creatures are known for, a beak is small.
    pub const fn harm(self) -> u64 {
        match self {
            Natural::Fist | Natural::Foot | Natural::Acid => 1000,
            Natural::Butt | Natural::Coils | Natural::Wings => 1100,
            Natural::Claws | Natural::Antlers | Natural::Sting => 1200,
            Natural::Bite | Natural::Horns | Natural::Tusks | Natural::Hooves => 1300,
            Natural::Spurs => 900,
            Natural::Beak => 700,
        }
    }

    /// The venom it carries when `kind` strikes with it (Bestiary plan PR
    /// 10, `CreatureKind::venom`), as the poison a wound takes
    /// (`coating::wound`), getting in as a coating does (`coating::enters`).
    pub fn venom(self, kind: CreatureKind) -> Option<Coating> {
        kind.venom(self).map(|venom| venom.coating())
    }
}

impl Weapon {
    /// Striking with the body this way: unarmed (no blade, weighing nothing, so
    /// as quick as a punch and practising the kind's unarmed skill), with its
    /// own split and harm.
    pub const fn natural(natural: Natural) -> Self {
        Self {
            split: natural.split(),
            natural: Some(natural),
            wear: super::WeaponWear::flesh(natural.hardness()),
            ..Weapon::UNARMED
        }
    }
}
