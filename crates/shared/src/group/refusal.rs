//! Why a group ask came to nothing, worded by the client from `group.ftl`.

use serde::{Deserialize, Serialize};

/// Why an ask was refused, or what became of an invite the player sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupRefusal {
    /// Nobody of this name is playing.
    NotOnline { name: String },
    /// Only the leader may do that.
    NotLeader,
    /// The group is full, pending invites and members' hirelings counted.
    Full { size: u8 },
    /// They are in a group already.
    InGroup { name: String },
    /// They have an invite waiting already.
    Invited { name: String },
    /// The player can't invite, remove or promote themselves.
    Yourself,
    /// The player isn't in a group.
    NoGroup,
    /// That isn't a member of the player's group.
    NotMember,
    /// The invite being answered is no longer open.
    NoInvite,
    /// They said no to the player's invite.
    Denied { name: String },
    /// The player's invite to them lapsed, unanswered.
    Lapsed { name: String },
}

impl GroupRefusal {
    /// Every kind, with sample values (tests).
    pub const SAMPLES: [Self; 11] = [
        Self::NotOnline {
            name: String::new(),
        },
        Self::NotLeader,
        Self::Full { size: 6 },
        Self::InGroup {
            name: String::new(),
        },
        Self::Invited {
            name: String::new(),
        },
        Self::Yourself,
        Self::NoGroup,
        Self::NotMember,
        Self::NoInvite,
        Self::Denied {
            name: String::new(),
        },
        Self::Lapsed {
            name: String::new(),
        },
    ];

    /// Its message in `group.ftl`.
    pub fn key(&self) -> &'static str {
        match self {
            Self::NotOnline { .. } => "group-not-online",
            Self::NotLeader => "group-not-leader",
            Self::Full { .. } => "group-full",
            Self::InGroup { .. } => "group-in-group",
            Self::Invited { .. } => "group-invited-already",
            Self::Yourself => "group-yourself",
            Self::NoGroup => "group-no-group",
            Self::NotMember => "group-not-member",
            Self::NoInvite => "group-no-invite",
            Self::Denied { .. } => "group-denied",
            Self::Lapsed { .. } => "group-lapsed",
        }
    }

    /// Its values by name, as the message uses them.
    pub fn args(&self) -> Vec<(String, String)> {
        match self {
            Self::NotOnline { name }
            | Self::InGroup { name }
            | Self::Invited { name }
            | Self::Denied { name }
            | Self::Lapsed { name } => vec![("name".into(), name.clone())],
            Self::Full { size } => vec![("size".into(), size.to_string())],
            _ => Vec::new(),
        }
    }
}
