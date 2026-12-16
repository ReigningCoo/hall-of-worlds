//! Keeping companions at The Way Inn (companions plan PR 5): those a
//! character owns but hasn't with them stay in their own room there, one
//! hireling a bed and one pet a pet's basket (`furniture::Bed`), the beds
//! their rooms start with counted with the ones they put down. Escortees are
//! never kept. Owning one more is allowed while it can be with them or kept.

use super::{CompanionKind, CompanionRefusal, WithYou};
use crate::furniture::{Furniture, Piece};

/// How many companions a character's own rooms at the inn keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keeping {
    /// Beds, one hireling each.
    pub beds: u8,
    /// Pets' baskets, one pet each.
    pub pet_beds: u8,
}

impl Keeping {
    /// The beds and baskets among `pieces` (the furniture in their own
    /// rooms).
    pub fn of<'a>(pieces: impl IntoIterator<Item = &'a Piece>) -> Self {
        let mut keeping = Self::default();
        for piece in pieces {
            let Furniture::Bed { bed } = piece.furniture else {
                continue;
            };
            let count = match bed.is_for_pets() {
                true => &mut keeping.pet_beds,
                false => &mut keeping.beds,
            };
            *count = count.saturating_add(1);
        }
        keeping
    }

    /// Whether one more companion of `kind` may be kept, `kept` there
    /// already; else why not.
    pub fn may_keep(self, kind: CompanionKind, kept: WithYou) -> Result<(), CompanionRefusal> {
        match kind {
            CompanionKind::Escort => Err(CompanionRefusal::NotKept),
            CompanionKind::Hireling if kept.hirelings >= self.beds => Err(CompanionRefusal::NoBed),
            CompanionKind::Pet if kept.pets >= self.pet_beds => Err(CompanionRefusal::NoPetBed),
            _ => Ok(()),
        }
    }
}

/// Where a companion of `kind` goes on coming to be owned: with its owner
/// (`true`) if it may be (`brought`, from `may_bring`), else kept at the inn
/// (`false`) if a bed or basket is free there, else refused (owner,
/// 2026-12-16: owning more than with you and beds is refused, with a reason).
pub fn may_own(
    kind: CompanionKind,
    brought: Result<(), CompanionRefusal>,
    kept: WithYou,
    keeping: Keeping,
) -> Result<bool, CompanionRefusal> {
    if brought.is_ok() {
        return Ok(true);
    }
    match keeping.may_keep(kind, kept) {
        Ok(()) => Ok(false),
        Err(CompanionRefusal::NotKept) => brought.map(|()| true),
        Err(_) if kind == CompanionKind::Pet => Err(CompanionRefusal::NoRoomForPet),
        Err(_) => Err(CompanionRefusal::NoRoomForHireling),
    }
}
