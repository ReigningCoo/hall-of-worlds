//! The messages of chat: what a client asks (`ChatAsk`) and the lines it is
//! told (`ChatLine`).

use serde::{Deserialize, Serialize};

use super::SystemLine;
use crate::role::RoleBadge;

/// A line a client sends (`ClientMessage::Chat`). Its `Debug` never shows
/// the words or a claim's code, so logs can't hold them.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatAsk {
    /// Said to everyone.
    Say(String),
    /// Something the speaker does, to everyone.
    Me(String),
    /// Told to the player of this name alone.
    Tell { to: String, text: String },
    /// Claiming the server with this code: a wrong one is an unknown command.
    Claim(String),
    /// Said to the speaker's group (`shared::group`).
    Group(String),
}

impl std::fmt::Debug for ChatAsk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let what = match self {
            Self::Say(_) => "Say",
            Self::Me(_) => "Me",
            Self::Tell { .. } => "Tell",
            Self::Claim(_) => "Claim",
            Self::Group(_) => "Group",
        };
        write!(f, "ChatAsk::{what}(..)")
    }
}

/// What kind of line it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatKind {
    Say,
    Me,
    /// Told to the player by `name`.
    TellFrom,
    /// The player's own tell, shown back to them: `name` is who it went to.
    TellTo,
    /// The server's own (`SystemLine`): `text` is its message in `chat.ftl`.
    System,
    /// Said to the hearer's group, by `name` (the hearer too).
    Group,
}

/// Where the speaker is, from the hearer's side, for colouring their name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Where {
    /// On the hearer's planet.
    #[default]
    Same,
    /// In the Hall of Worlds or The Way Inn.
    HallOrInn,
    /// On another planet.
    Elsewhere,
}

impl Where {
    /// Where a speaker on `planet` (or in the Hall or the inn) is for a hearer
    /// on `hearer`'s planet.
    pub fn of<P: PartialEq>(planet: P, hall_or_inn: bool, hearer: P) -> Self {
        if hall_or_inn {
            Self::HallOrInn
        } else if planet == hearer {
            Self::Same
        } else {
            Self::Elsewhere
        }
    }
}

/// A line of chat for one player (`ServerMessage::Chat`). For `System` lines
/// `text` is a message in `chat.ftl` and `args` its values by name;
/// otherwise `text` is the words, with any items written in as snapshots.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatLine {
    pub kind: ChatKind,
    /// The speaker's name (for `TellTo`, who it went to); empty for `System`.
    pub name: String,
    /// Their staff mark, if shown as a marked role (`role::is_marked`).
    pub mark: Option<RoleBadge>,
    pub place: Where,
    pub text: String,
    pub args: Vec<(String, String)>,
}

impl ChatLine {
    /// The server's own line.
    pub fn system(line: SystemLine) -> Self {
        Self {
            kind: ChatKind::System,
            name: String::new(),
            mark: None,
            place: Where::Same,
            text: line.key().into(),
            args: line.args(),
        }
    }
}
