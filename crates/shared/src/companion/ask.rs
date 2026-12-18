//! What a client asks of its companions (`ClientMessage::Companion`).

use serde::{Deserialize, Serialize};

use super::{GearPlace, Script, Stance, Toggles, Trick};
use crate::id::Id;

/// An order to one of the player's own companions, named by its id. The
/// server checks it is theirs and may be told this.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompanionAsk {
    /// Takes up this stance.
    Stance { who: Id, stance: Stance },
    /// A hireling's script: `None` for the one its skills and gear suit.
    Script { who: Id, script: Option<Script> },
    /// A hireling's switches.
    Toggles { who: Id, toggles: Toggles },
    /// Calls it by another name.
    Rename { who: Id, name: String },
    /// Lets it go: a hireling leaves with what it was given, a pet goes free.
    Dismiss(Id),
    /// At The Way Inn: one kept there comes with them again (PR 5).
    Call(Id),
    /// At The Way Inn: one with them stays in their room, in a free bed or
    /// basket (PR 5).
    Leave(Id),
    /// A training session in a trick for a pet beside them (PR 9): it lasts
    /// `training::TRAIN_SECONDS`, the client showing its bar.
    Train { who: Id, trick: Trick },
    /// Does a trick it knows from now, or none (PR 9).
    Trick { who: Id, trick: Option<Trick> },
    /// The top one of a carried stack let go of on it (companions' home
    /// plan PR 7): eaten, drunk, read or learnt (`fed::given_use`).
    Give { who: Id, item: Id },
    /// Its Character panel opened (companions' home plan PR 8): tell its
    /// `CompanionSheet` now and whenever it changes, until `Unlook`.
    Look(Id),
    /// Its Character panel closed.
    Unlook(Id),
    /// Moves `item` from `from` to `to` on its panel, one of them its own
    /// (`GearPlace::is_theirs`): only in its owner's room at The Way Inn
    /// with it there. Giving raises its morale by the worth, taking lowers
    /// it, refused under `morale_rules::TAKING_FLOOR`; what it is made to
    /// wear is locked on.
    Move {
        who: Id,
        item: Id,
        from: GearPlace,
        to: GearPlace,
    },
    /// Work at a craft (companions' home plan PR 11), in place of anything
    /// it was working at.
    Work { who: Id, work: Box<super::Work> },
    /// Stop working.
    StopWork(Id),
}

impl CompanionAsk {
    /// The companion it is about.
    pub fn who(&self) -> Id {
        match self {
            Self::Stance { who, .. }
            | Self::Script { who, .. }
            | Self::Toggles { who, .. }
            | Self::Rename { who, .. }
            | Self::Train { who, .. }
            | Self::Trick { who, .. }
            | Self::Give { who, .. }
            | Self::Move { who, .. }
            | Self::Work { who, .. } => *who,
            Self::Dismiss(who)
            | Self::Call(who)
            | Self::Leave(who)
            | Self::Look(who)
            | Self::Unlook(who)
            | Self::StopWork(who) => *who,
        }
    }
}
