//! What a client is told of groups (`ServerMessage::Group`).

use serde::{Deserialize, Serialize};

use super::{GroupRefusal, Member};
use crate::bonus::Effect;
use crate::id::Id;
use crate::spot::Spot;

/// News of the player's group, or of an invite to one. Members' Health and
/// Mana come as `ServerMessage::Vitals` with `who` set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupNews {
    /// The player's group as it is now: on joining it, logging in and any
    /// change. `invited` are the pending invites (id and name), which count
    /// towards `size`, the server's limit, as members' hirelings do.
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
    /// Where member `who` is, on the player's own level or world map, in
    /// the map's measure (`protocol::moves`: world map points on the world
    /// map, units on a level); `None` once they are no longer there (gone
    /// elsewhere, offline, or out of the group). Sent as they move, a few
    /// times a second at most; never in the Hall.
    Where { who: Id, spot: Option<Spot> },
    /// The player is in no group now: they left, were removed or it ended.
    Ended,
    /// An ask was refused, or an invite the player sent was answered no or
    /// lapsed.
    Refused(GroupRefusal),
}
