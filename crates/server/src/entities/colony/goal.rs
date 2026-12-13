//! `Goal`: what a colony is about, picked once a tick for the whole hive, and
//! `Orders`: what each member is told of it.

use shared::behaviour::{Defence, HiveWeights};
use shared::id::Id;

/// What a colony is about. Its castes each follow it in their own way
/// (`wants`, `errand`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Goal {
    /// Keeping the nest: members stay home, soldiers about the queen.
    #[default]
    Guard,
    /// Fetching food: workers go out along the scouts' trail to `at`.
    Forage { at: (i64, i64) },
    /// Ranging out to new ground: scouts go towards `toward`.
    Expand { toward: (i64, i64) },
    /// Someone has come within its breed's defence (`Defence`): the colony
    /// turns on them.
    Defend { against: Id, at: (i64, i64) },
    /// An alarm scent lies at `at`: those it recruits go there.
    Alarm { at: (i64, i64) },
    /// Its queen is dead: the colony is broken, members scatter or fight on
    /// by breed (`fights_on`).
    Broken,
}

impl Goal {
    /// What it is called in Inspect.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Guard => "guard",
            Self::Forage { .. } => "forage",
            Self::Expand { .. } => "expand",
            Self::Defend { .. } => "defend",
            Self::Alarm { .. } => "alarm",
            Self::Broken => "broken",
        }
    }
}

/// What a member is told of its colony each tick (kept on `Think`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Orders {
    pub goal: Goal,
    /// Its breed's weights (`Breed::weights`).
    pub weights: HiveWeights,
    /// When its breed turns on intruders (`Breed::defence`).
    pub defence: Defence,
    /// Where its queen lives (her home), while she lives.
    pub queen_at: Option<(i64, i64)>,
    /// Where a fresh alarm scent lies, whatever the goal.
    pub alarm: Option<(i64, i64)>,
}

/// A breed protecting at least this much has its workers and scouts fight
/// for the colony, and its members fight on once the queen is dead; less, and
/// they get away (owner, 2026-12-13: red ants swarm, black ones let be).
pub(crate) const FIGHTING: u8 = 60;

impl Orders {
    /// Whether its workers and scouts fight for the colony.
    pub(crate) fn fights(&self) -> bool {
        self.weights.protecting >= FIGHTING
    }
}
