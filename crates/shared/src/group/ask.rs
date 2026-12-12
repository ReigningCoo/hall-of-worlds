//! What a client asks of groups (`ClientMessage::Group`).

use serde::{Deserialize, Serialize};

use crate::id::Id;

/// An ask about groups. Players are named by their character's id (as
/// `EntityLook::id`), except an invite, which names whoever is to be asked
/// as typed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupAsk {
    /// Invites the player of this name: the leader's, or anyone's not in a
    /// group (who becomes its leader).
    Invite(String),
    /// Cancels the pending invite of this player: the leader's.
    Cancel(Id),
    /// Answers an invite from `by`: allowing joins their group.
    Answer { by: Id, allow: bool },
    /// Removes this member: the leader's.
    Remove(Id),
    /// Makes this member the leader: the leader's.
    Promote(Id),
    /// Leaves the group.
    Leave,
}
