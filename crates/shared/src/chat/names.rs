//! The commands by name, for completing what is typed (the client's Tab),
//! kept beside `parse` so the two stay in step.

/// The commands' main names, alphabetical (not their short forms, such as
/// `/t` or `/whisper`, so cycling through them stays short).
pub const COMMANDS: [&str; 8] = [
    "claim", "group", "help", "me", "reply", "say", "tell", "trade",
];

/// What a command's first word after its name is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A player's name: `/tell` and its short forms.
    Player,
    /// Someone near enough to trade with: `/trade`.
    TradePartner,
    /// A member of the player's group: `/group remove` and `/group promote`.
    Member,
    /// Someone the player's group has invited: `/group cancel`.
    Invited,
}

/// `/group`'s subcommands, alphabetical (not `kick`, the same as `remove`).
pub const GROUP_SUBCOMMANDS: [&str; 6] = ["cancel", "chat", "invite", "leave", "promote", "remove"];

/// What a `/group` subcommand (any case) takes, if it takes a name:
/// `invite` a player, `remove` (or `kick`) and `promote` a member, `cancel`
/// someone invited.
pub fn group_target(sub: &str) -> Option<Target> {
    match sub.to_lowercase().as_str() {
        "invite" => Some(Target::Player),
        "remove" | "kick" | "promote" => Some(Target::Member),
        "cancel" => Some(Target::Invited),
        _ => None,
    }
}

/// Whether a `/group` subcommand needs nothing after it: sent as it is when
/// completed by Enter.
pub fn group_alone(sub: &str) -> bool {
    matches!(sub.to_lowercase().as_str(), "leave" | "chat")
}

/// What a command word (without its `/`, any case) takes first, if it takes
/// a name.
pub fn target_of(word: &str) -> Option<Target> {
    match word.to_lowercase().as_str() {
        "tell" | "t" | "w" | "whisper" => Some(Target::Player),
        "trade" => Some(Target::TradePartner),
        _ => None,
    }
}

/// Whether a command word (without its `/`) needs nothing after it: sent as
/// it is when completed by Enter (`/group` alone opens the Group panel).
pub fn complete_alone(word: &str) -> bool {
    matches!(word.to_lowercase().as_str(), "help" | "?" | "group")
}
