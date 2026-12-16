//! What a client is told of its companions (`ServerMessage::Companion`).

use serde::{Deserialize, Serialize};

use super::{Companion, CompanionRefusal};
use crate::mob::EntityLook;

/// One of the player's companions as told: its record, its look for a
/// picture, and whether it is with them (else kept at The Way Inn).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owned {
    pub companion: Companion,
    pub look: EntityLook,
    pub with_you: bool,
}

/// News of the player's own companions. Their Health and Mana come as
/// `ServerMessage::Vitals` with `who` set, as group members' do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompanionNews {
    /// Every companion the player owns: on joining, and when one joins or
    /// goes.
    All(Vec<Owned>),
    /// One of them changed (stance, script, toggles, name, morale, tricks,
    /// where it is).
    Changed(Box<Owned>),
    /// An ask was refused.
    Refused(CompanionRefusal),
}
