//! What a client is told of groups (`ServerMessage::Group`).

use serde::{Deserialize, Serialize};

use super::{GroupRefusal, Member};
use crate::bonus::Effect;
use crate::id::Id;

/// News of the player's group, or of an invite to one. Members' Health and
/// Mana come as `ServerMessage::Vitals` with `who` set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupNews {
    /// The player's group as it is now: on joining it, logging in and any
    /// change. `invited` are the pending invites (id and name), which count
    /// towards `size`, the server's limit.
    Members {
        leader: Id,
        members: Vec<Member>,
        invited: Vec<(Id, String)>,
        size: u8,
    },
    /// `by` (called `name`) invites the player into their group: to be
    /// answered with `GroupAsk::Answer`.
    Invited { by: Id, name: String },
    /// The invite from `by` is no longer open (cancelled, lapsed, or they
    /// logged out): its requester goes.
    Uninvited { by: Id },
    /// A member's lasting effects, as their own sheet has them (never what
    /// they haven't recognised yet), whenever they change and on joining.
    Effects { who: Id, effects: Vec<Effect> },
    /// The player is in no group now: they left, were removed or it ended.
    Ended,
    /// An ask was refused, or an invite the player sent was answered no or
    /// lapsed.
    Refused(GroupRefusal),
}
