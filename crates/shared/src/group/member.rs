//! A member of a group, as members are told of each other.

use serde::{Deserialize, Serialize};

use crate::id::Id;
use crate::mob::EntityLook;

/// One member of a group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    /// Their character's id (as `EntityLook::id`).
    pub id: Id,
    pub name: String,
    /// How they look, for their picture: where they are and how they feel
    /// mean nothing here (0 and `Feeling::None`).
    pub look: EntityLook,
    /// Whether they are playing now: logged out, they stay in the group,
    /// shown greyed.
    pub online: bool,
    /// Their hirelings with them, someone escorted too: each takes a place
    /// in the group.
    pub hirelings: u8,
}
