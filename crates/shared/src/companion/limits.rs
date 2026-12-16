//! How many companions a character may have with them: by skill, by the group
//! size, and hirelings taking group slots.

use super::{CompanionKind, CompanionRefusal};
use crate::herb::cube_root;
use crate::skill::{SkillId, Skills};

/// How many of a kind a skill at `percent` allows with you:
/// `max(1, ⌊∛percent⌋)`, so 1 at first, 2 at 8%, 3 at 27%, 4 at 64%, 5 at a
/// specialised 125%.
pub fn limit(percent: u32) -> u8 {
    cube_root(percent).clamp(1, u32::from(u8::MAX)) as u8
}

/// How many pets and hirelings a character's skills allow with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// From Social › Animals.
    pub pets: u8,
    /// From Social › Leading; escortees count as hirelings.
    pub hirelings: u8,
}

impl Limits {
    /// The limits these skills give.
    pub fn of(skills: &Skills) -> Self {
        let of = |kind: CompanionKind| {
            limit(SkillId::find(kind.skill_path()).map_or(0, |id| skills.percent(id)))
        };
        Self {
            pets: of(CompanionKind::Pet),
            hirelings: of(CompanionKind::Hireling),
        }
    }
}

/// The companions a character has with them now (not those kept at The Way
/// Inn).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WithYou {
    pub pets: u8,
    /// Hirelings and escortees.
    pub hirelings: u8,
}

impl WithYou {
    /// Counts these kinds.
    pub fn of(kinds: impl IntoIterator<Item = CompanionKind>) -> Self {
        kinds.into_iter().fold(Self::default(), |mut with, kind| {
            match kind.is_hireling() {
                true => with.hirelings = with.hirelings.saturating_add(1),
                false => with.pets = with.pets.saturating_add(1),
            }
            with
        })
    }

    /// Pets and hirelings together.
    pub fn total(self) -> u8 {
        self.pets.saturating_add(self.hirelings)
    }
}

/// A group's slots as they are taken: players, pending invites and every
/// member's hirelings (pets take none). A player in no group is a group of
/// one for this.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupSlots {
    pub players: u8,
    pub invites: u8,
    pub hirelings: u8,
}

impl GroupSlots {
    /// Slots taken.
    pub fn used(self) -> u8 {
        (self.players)
            .saturating_add(self.invites)
            .saturating_add(self.hirelings)
    }

    /// Whether another player, invite or hireling fits in a group of `size`
    /// at most (`group::group_size`).
    pub fn has_room(self, size: u8) -> bool {
        self.used() < size
    }
}

/// Whether one more companion of `kind` may be with its owner, who has
/// `with_you` already and these `limits`, in a group with these `slots` of
/// `size` at most; else why not.
pub fn may_bring(
    kind: CompanionKind,
    with_you: WithYou,
    limits: Limits,
    slots: GroupSlots,
    size: u8,
) -> Result<(), CompanionRefusal> {
    if kind.is_hireling() && with_you.hirelings >= limits.hirelings {
        return Err(CompanionRefusal::TooManyHirelings {
            most: limits.hirelings,
        });
    }
    if !kind.is_hireling() && with_you.pets >= limits.pets {
        return Err(CompanionRefusal::TooManyPets { most: limits.pets });
    }
    if with_you.total() >= size {
        return Err(CompanionRefusal::TooManyWithYou { most: size });
    }
    if kind.is_hireling() && !slots.has_room(size) {
        return Err(CompanionRefusal::GroupFull { size });
    }
    Ok(())
}
