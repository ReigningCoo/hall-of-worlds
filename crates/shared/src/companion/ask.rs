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
}
