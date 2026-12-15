//! Acid (Bestiary plan PR 14): an ooze's or a slime's jelly eats whatever
//! touches it, by the kind's own table. Its blows wear armour and shields as
//! something harder than steel would, and faster (`Striking::of_kind`); a
//! weapon, boot or shield striking one wears as if it met that hardness
//! (`touching`). First guesses, to balance by playing.

use super::combat_wear::Striking;
use crate::combat::Met;
use crate::creature::CreatureKind;

/// How a kind's acid wears what it touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Acid {
    /// As hard as what it counts as meeting (steel 100): what it wears
    /// things by, however soft the jelly is.
    pub strength: u16,
    /// How much faster it wears armour than a blow would, per mille.
    pub bite: u16,
}

/// An ooze's: strong, eating through steel as if it were harder.
pub const OOZE_ACID: Acid = Acid {
    strength: 150,
    bite: 3000,
};

/// A slime's: as steel to what meets it, eating armour twice as fast.
pub const SLIME_ACID: Acid = Acid {
    strength: 100,
    bite: 2000,
};

impl CreatureKind {
    /// Its acid, if its body is acid.
    pub const fn acid(self) -> Option<Acid> {
        match self {
            CreatureKind::Ooze => Some(OOZE_ACID),
            CreatureKind::Slime => Some(SLIME_ACID),
            _ => None,
        }
    }
}

impl Striking {
    /// A blow by `kind`: its acid's, if it has one, instead of its weapon's
    /// hardness and bite.
    pub fn of_kind(self, kind: CreatureKind) -> Self {
        match kind.acid() {
            Some(acid) => Self {
                hardness: acid.strength,
                bite: acid.bite,
                ..self
            },
            None => self,
        }
    }
}

/// What a blow on `kind` met: with its acid too, if it has one, so what
/// struck wears by it.
pub fn touching(kind: CreatureKind, met: Met) -> Met {
    match kind.acid() {
        Some(acid) => met.meeting(acid.strength),
        None => met,
    }
}

#[cfg(test)]
mod tests;
