//! What a companion is to its owner: a pet, a hireling, or a quest's escortee.

use serde::{Deserialize, Serialize};

/// What kind of companion: decides which skill limits it, whether it takes a
/// group slot, and what it may be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompanionKind {
    /// An animal, bought or tamed: instinct, stances and trained tricks only.
    Pet,
    /// A person hired at a town's Inn or Tavern, paid a wage.
    Hireling,
    /// An escort quest's escortee, a hireling for the quest's duration: no
    /// wage (the quest pays), never kept at The Way Inn, never looted, and
    /// never leaving its planet.
    Escort,
}

impl CompanionKind {
    /// Every kind.
    pub const ALL: [Self; 3] = [Self::Pet, Self::Hireling, Self::Escort];

    /// The skill whose value limits how many of this kind may be with their
    /// owner: Social › Animals for pets, Social › Leading for the rest.
    pub fn skill_path(self) -> &'static str {
        match self {
            Self::Pet => "social/animals",
            Self::Hireling | Self::Escort => "social/leading",
        }
    }

    /// Whether it is a person, counted as a hireling: limited by Leading,
    /// taking a group slot, with a behaviour script and toggles.
    pub fn is_hireling(self) -> bool {
        !matches!(self, Self::Pet)
    }
}
