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
