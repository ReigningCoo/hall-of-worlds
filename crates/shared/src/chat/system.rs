//! The server's own chat lines, worded by the client from `chat.ftl`.

/// A line from the server, shown with the gold `*** SYSTEM ***` mark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SystemLine {
    /// A command the server doesn't know (a wrong claim code too).
    UnknownCommand,
    /// Nobody of this name is playing.
    NotOnline { name: String },
    /// The line was longer than `MAX_CHAT`.
    TooLong,
    /// Lines came faster than `ChatRate` allows.
    TooFast,
    /// The speaker's role doesn't let them chat (Moderated).
    NotAllowed,
    /// An item written in the line isn't carried by the speaker.
    NotCarried,
    /// The server was claimed: the speaker is its Owner now.
    Claimed,
    /// A guest can't claim the server.
    ClaimGuest,
    /// A line for the speaker's group, who is in none.
    NoGroup,
}

impl SystemLine {
    /// Every kind, with sample values (tests).
    pub const SAMPLES: [Self; 9] = [
        Self::UnknownCommand,
        Self::NotOnline {
            name: String::new(),
        },
        Self::TooLong,
        Self::TooFast,
        Self::NotAllowed,
        Self::NotCarried,
        Self::Claimed,
        Self::ClaimGuest,
        Self::NoGroup,
    ];

    /// Its message in `chat.ftl`.
    pub fn key(&self) -> &'static str {
        match self {
            Self::UnknownCommand => "chat-unknown-command",
            Self::NotOnline { .. } => "chat-not-online",
            Self::TooLong => "chat-too-long",
            Self::TooFast => "chat-too-fast",
            Self::NotAllowed => "chat-not-allowed",
            Self::NotCarried => "chat-not-carried",
            Self::Claimed => "chat-claimed",
            Self::ClaimGuest => "chat-claim-guest",
            Self::NoGroup => "chat-no-group",
        }
    }

    /// Its values by name, as the message uses them.
    pub fn args(&self) -> Vec<(String, String)> {
        match self {
            Self::NotOnline { name } => vec![("name".into(), name.clone())],
            Self::TooLong => vec![("most".into(), super::MAX_CHAT.to_string())],
            _ => Vec::new(),
        }
    }
}
