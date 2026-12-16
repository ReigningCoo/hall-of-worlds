//! What a client asks of its companions (`ClientMessage::Companion`).

use serde::{Deserialize, Serialize};

use super::{Script, Stance, Toggles};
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
}

impl CompanionAsk {
    /// The companion it is about.
    pub fn who(&self) -> Id {
        match self {
            Self::Stance { who, .. }
            | Self::Script { who, .. }
            | Self::Toggles { who, .. }
            | Self::Rename { who, .. } => *who,
            Self::Dismiss(who) | Self::Call(who) | Self::Leave(who) => *who,
        }
    }
}
