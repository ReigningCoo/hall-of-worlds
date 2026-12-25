//! Groups (the owner's name for parties): players who play together. A leader
//! invites players by name, who allow or deny it; the leader may cancel an
//! invite, remove a member or make another the leader; anyone may leave.
//! Pending invites count towards the server's limit. The server keeps groups
//! in memory only: a member who logs out stays in, shown greyed, and the group
//! ends once no member is online.
//!
//! What a client asks (`GroupAsk`) and is told (`GroupNews`), the members as
//! told (`Member`) and why an ask was refused (`GroupRefusal`, worded in
//! `group.ftl`). The server's side is its `connections/group`.

mod ask;
mod member;
mod news;
mod refusal;

use serde::{Deserialize, Serialize};

pub use ask::GroupAsk;
pub use member::Member;
pub use news::GroupNews;
pub use refusal::GroupRefusal;

/// The most in a group, pending invites and hirelings counted, unless a server sets
/// its own (`HOW_GROUP_SIZE`).
pub const DEFAULT_GROUP_SIZE: u8 = 6;

/// The least a server's limit may be: a leader and one more.
pub const LEAST_GROUP_SIZE: u8 = 2;

/// Seconds an invite waits for an answer before it lapses.
pub const INVITE_SECONDS: u64 = 60;

/// A group, as the server numbers them while it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct GroupId(pub u64);

/// A server's limit as set (`HOW_GROUP_SIZE`): 0 for the default, never
/// under `LEAST_GROUP_SIZE`.
pub fn group_size(set: u8) -> u8 {
    match set {
        0 => DEFAULT_GROUP_SIZE,
        set => set.max(LEAST_GROUP_SIZE),
    }
}

#[cfg(test)]
mod tests;
